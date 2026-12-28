//! Mã hóa nội dung tin (RFC 8291) và ký tên máy chủ (RFC 8292).
//! Hãng điện thoại chỉ chuyển tin, không đọc được nội dung.

use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use ring::{
    aead, agreement,
    error::Unspecified,
    hkdf,
    rand::{SecureRandom, SystemRandom},
    signature::{ECDSA_P256_SHA256_FIXED_SIGNING, EcdsaKeyPair, KeyPair},
};
use serde_json::json;

pub const PUBLIC_KEY_LEN: usize = 65;
pub const AUTH_LEN: usize = 16;
const SALT_LEN: usize = 16;
const RECORD_SIZE: u32 = 4096;

/// Độ dài khóa cần lấy ra từ HKDF.
struct Length(usize);

impl hkdf::KeyType for Length {
    fn len(&self) -> usize {
        self.0
    }
}

/// Khóa ký của máy chủ.
pub struct SigningKey(EcdsaKeyPair);

impl SigningKey {
    /// Tạo khóa mới, trả về dạng lưu được vào database.
    pub fn generate() -> Result<Vec<u8>, Unspecified> {
        let key =
            EcdsaKeyPair::generate_pkcs8(&ECDSA_P256_SHA256_FIXED_SIGNING, &SystemRandom::new())?;
        Ok(key.as_ref().to_vec())
    }

    pub fn read(private_key: &[u8]) -> Result<Self, Unspecified> {
        EcdsaKeyPair::from_pkcs8(
            &ECDSA_P256_SHA256_FIXED_SIGNING,
            private_key,
            &SystemRandom::new(),
        )
        .map(Self)
        .map_err(|_| Unspecified)
    }

    pub fn public_key(&self) -> String {
        URL_SAFE_NO_PAD.encode(self.0.public_key())
    }

    /// Header `Authorization`. `audience` là địa chỉ gốc của hãng nhận tin.
    pub fn authorization(
        &self,
        audience: &str,
        contact: &str,
        expires_at: i64,
    ) -> Result<String, Unspecified> {
        let header = URL_SAFE_NO_PAD.encode(json!({ "typ": "JWT", "alg": "ES256" }).to_string());
        let claims = URL_SAFE_NO_PAD
            .encode(json!({ "aud": audience, "exp": expires_at, "sub": contact }).to_string());
        let signed = format!("{header}.{claims}");
        let signature = self.0.sign(&SystemRandom::new(), signed.as_bytes())?;
        Ok(format!(
            "vapid t={signed}.{}, k={}",
            URL_SAFE_NO_PAD.encode(signature),
            self.public_key()
        ))
    }
}

/// Mã hóa để chỉ đúng điện thoại đó đọc được.
pub fn encrypt(
    message: &[u8],
    phone_public_key: &[u8],
    phone_auth: &[u8],
) -> Result<Vec<u8>, Unspecified> {
    // Bước 1: Mỗi tin dùng một cặp khóa và một chuỗi ngẫu nhiên riêng
    let random = SystemRandom::new();
    let mut salt = [0u8; SALT_LEN];
    random.fill(&mut salt)?;
    let private_key = agreement::EphemeralPrivateKey::generate(&agreement::ECDH_P256, &random)?;
    let public_key = private_key.compute_public_key()?;

    // Bước 2: Tính khóa chung với điện thoại
    let phone_key = agreement::UnparsedPublicKey::new(&agreement::ECDH_P256, phone_public_key);
    let secret = agreement::agree_ephemeral(private_key, &phone_key, |shared| {
        let info: &[&[u8]] = &[b"WebPush: info\0", phone_public_key, public_key.as_ref()];
        derive::<32>(phone_auth, shared, info)
    })??;
    let key = derive::<16>(&salt, &secret, &[b"Content-Encoding: aes128gcm\0"])?;
    let nonce = derive::<12>(&salt, &secret, &[b"Content-Encoding: nonce\0"])?;

    // Bước 3: Mã hóa. Số 2 đánh dấu đây là đoạn cuối của tin
    let mut sealed = message.to_vec();
    sealed.push(2);
    aead::LessSafeKey::new(aead::UnboundKey::new(&aead::AES_128_GCM, &key)?)
        .seal_in_place_append_tag(
            aead::Nonce::assume_unique_for_key(nonce),
            aead::Aad::empty(),
            &mut sealed,
        )?;

    // Bước 4: Ghép phần đầu để điện thoại tính lại được khóa
    let mut body = salt.to_vec();
    body.extend(RECORD_SIZE.to_be_bytes());
    body.push(PUBLIC_KEY_LEN as u8);
    body.extend(public_key.as_ref());
    body.extend(sealed);
    Ok(body)
}

fn derive<const N: usize>(
    salt: &[u8],
    secret: &[u8],
    info: &[&[u8]],
) -> Result<[u8; N], Unspecified> {
    let mut output = [0u8; N];
    hkdf::Salt::new(hkdf::HKDF_SHA256, salt)
        .extract(secret)
        .expand(info, Length(N))?
        .fill(&mut output)?;
    Ok(output)
}

#[cfg(test)]
mod tests {
    use ring::signature::{ECDSA_P256_SHA256_FIXED, UnparsedPublicKey};

    use super::*;

    /// Đóng vai điện thoại: tự tính lại khóa từ phần đầu của tin rồi mở.
    fn open(private_key: agreement::EphemeralPrivateKey, auth: &[u8], body: &[u8]) -> Vec<u8> {
        let own_key = private_key.compute_public_key().unwrap();
        let (salt, rest) = body.split_at(SALT_LEN);
        let (server_key, sealed) = rest[5..].split_at(PUBLIC_KEY_LEN);
        let peer = agreement::UnparsedPublicKey::new(&agreement::ECDH_P256, server_key);
        let secret = agreement::agree_ephemeral(private_key, &peer, |shared| {
            let info: &[&[u8]] = &[b"WebPush: info\0", own_key.as_ref(), server_key];
            derive::<32>(auth, shared, info).unwrap()
        })
        .unwrap();
        let key = derive::<16>(salt, &secret, &[b"Content-Encoding: aes128gcm\0"]).unwrap();
        let nonce = derive::<12>(salt, &secret, &[b"Content-Encoding: nonce\0"]).unwrap();
        let mut sealed = sealed.to_vec();
        aead::LessSafeKey::new(aead::UnboundKey::new(&aead::AES_128_GCM, &key).unwrap())
            .open_in_place(
                aead::Nonce::assume_unique_for_key(nonce),
                aead::Aad::empty(),
                &mut sealed,
            )
            .unwrap()
            .to_vec()
    }

    #[test]
    fn only_the_phone_can_read_the_message() {
        let random = SystemRandom::new();
        let phone =
            agreement::EphemeralPrivateKey::generate(&agreement::ECDH_P256, &random).unwrap();
        let public_key = phone.compute_public_key().unwrap();
        let auth = [7u8; AUTH_LEN];
        let body = encrypt("Vỡ ống tưới".as_bytes(), public_key.as_ref(), &auth).unwrap();
        assert_eq!(open(phone, &auth, &body), "Vỡ ống tưới\u{2}".as_bytes());
    }

    #[test]
    fn wrong_phone_key_is_refused() {
        assert!(encrypt(b"tin", &[4u8; PUBLIC_KEY_LEN], &[0; AUTH_LEN]).is_err());
    }

    #[test]
    fn authorization_is_signed_by_the_saved_key() {
        let key = SigningKey::read(&SigningKey::generate().unwrap()).unwrap();
        let header = key
            .authorization("https://fcm.googleapis.com", "mailto:a@example.com", 1)
            .unwrap();
        let (token, public_key) = header
            .strip_prefix("vapid t=")
            .and_then(|rest| rest.split_once(", k="))
            .unwrap();
        let (signed, signature) = token.rsplit_once('.').unwrap();
        let public_key = URL_SAFE_NO_PAD.decode(public_key).unwrap();
        UnparsedPublicKey::new(&ECDSA_P256_SHA256_FIXED, public_key)
            .verify(
                signed.as_bytes(),
                &URL_SAFE_NO_PAD.decode(signature).unwrap(),
            )
            .unwrap();
    }
}
