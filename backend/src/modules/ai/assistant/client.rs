use std::time::Duration;

use serde::Deserialize;
use serde_json::{Value, json};

use crate::error::AppError;

const URL: &str = "https://generativelanguage.googleapis.com";
/// Đọc hóa đơn dài có thể mất hơn 10 giây
const TIMEOUT: Duration = Duration::from_secs(45);
const LIST_TIMEOUT: Duration = Duration::from_secs(5);

/// Ảnh hoặc ghi âm gửi kèm, dạng base64.
pub struct Media<'a> {
    pub mime_type: &'static str,
    pub data: &'a str,
}

/// Một lần hỏi AI, trả lời theo đúng `schema`.
pub struct Question<'a> {
    pub model: &'a str,
    pub instruction: &'a str,
    pub text: &'a str,
    pub media: Vec<Media<'a>>,
    pub schema: Value,
}

/// Gọi Gemini. Khóa nằm trong `.env` của máy chủ, không bao giờ gửi về trình duyệt.
pub struct GeminiClient {
    http: reqwest::Client,
    key: Option<String>,
    url: String,
}

#[derive(Deserialize)]
struct Answer {
    #[serde(default)]
    candidates: Vec<Candidate>,
}

#[derive(Deserialize)]
struct Candidate {
    content: Option<Content>,
}

#[derive(Deserialize)]
struct Content {
    #[serde(default)]
    parts: Vec<Part>,
}

#[derive(Deserialize)]
struct Part {
    text: Option<String>,
    /// Phần AI tự suy nghĩ, không phải câu trả lời
    #[serde(default)]
    thought: bool,
}

#[derive(Deserialize)]
struct ModelList {
    #[serde(default)]
    models: Vec<ModelInfo>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ModelInfo {
    /// Dạng `models/gemini-...`
    name: String,
    #[serde(default)]
    supported_generation_methods: Vec<String>,
}

impl GeminiClient {
    pub fn new(key: Option<String>) -> reqwest::Result<Self> {
        Self::with_url(key, URL)
    }

    /// `url` khác chỉ dùng khi test.
    pub fn with_url(key: Option<String>, url: &str) -> reqwest::Result<Self> {
        // Đã cài rồi thì dùng luôn, như phần thời tiết
        #[allow(deprecated)]
        let _ = rustls::crypto::ring::default_provider().install_default();
        Ok(Self {
            http: reqwest::Client::builder().timeout(TIMEOUT).build()?,
            key,
            url: url.into(),
        })
    }

    pub fn is_enabled(&self) -> bool {
        self.key.is_some()
    }

    pub async fn ask(&self, question: Question<'_>) -> Result<Value, AppError> {
        let key = self.key.as_ref().ok_or(AppError::Unavailable(
            "Chưa bật AI. Điền GEMINI_API_KEY trong file .env của máy chủ",
        ))?;

        // Bước 1: Gửi câu hỏi
        let mut parts = vec![json!({ "text": question.text })];
        parts.extend(question.media.iter().map(
            |media| json!({ "inlineData": { "mimeType": media.mime_type, "data": media.data } }),
        ));
        let body = json!({
            "systemInstruction": { "parts": [{ "text": question.instruction }] },
            "contents": [{ "role": "user", "parts": parts }],
            "generationConfig": {
                "responseFormat": {
                    "text": { "mimeType": "APPLICATION_JSON", "schema": question.schema },
                },
            },
        });
        let url = format!(
            "{}/v1beta/models/{}:generateContent",
            self.url, question.model
        );
        let response = self
            .http
            .post(url)
            .header("x-goog-api-key", key)
            .json(&body)
            .send()
            .await
            .map_err(|error| {
                tracing::warn!(error = %error.without_url(), "gemini error");
                AppError::Unavailable("Không gọi được AI, thử lại sau ít phút")
            })?;

        // Bước 2: Google báo lỗi. Ghi log mã lỗi, không ghi nội dung người dùng gửi
        let status = response.status();
        if !status.is_success() {
            tracing::warn!(%status, model = question.model, "gemini error");
            return Err(AppError::Unavailable(match status.as_u16() {
                400 | 401 | 403 => "Google không nhận yêu cầu. Kiểm tra lại GEMINI_API_KEY",
                404 => "Không dùng được model đang chọn. Vào Cài đặt, Model AI để đổi",
                429 => "Đã hết lượt dùng AI hoặc hết tiền trong tài khoản Google",
                _ => "AI đang bận, thử lại sau ít phút",
            }));
        }

        // Bước 3: Lấy phần trả lời
        let unreadable = || AppError::Unavailable("AI trả lời không đọc được, hãy thử lại");
        let answer: Answer = response.json().await.map_err(|_| unreadable())?;
        let text: String = answer
            .candidates
            .into_iter()
            .take(1)
            .filter_map(|candidate| candidate.content)
            .flat_map(|content| content.parts)
            .filter(|part| !part.thought)
            .filter_map(|part| part.text)
            .collect();
        serde_json::from_str(&text).map_err(|_| unreadable())
    }

    /// Các model Gemini mà khóa này gọi được. Không hỏi được thì trả về danh sách trống.
    pub async fn list_models(&self) -> Vec<String> {
        let Some(key) = &self.key else {
            return Vec::new();
        };
        let request = self
            .http
            .get(format!("{}/v1beta/models?pageSize=1000", self.url))
            .timeout(LIST_TIMEOUT)
            .header("x-goog-api-key", key);
        let list = async {
            let response = request.send().await?.error_for_status()?;
            response.json::<ModelList>().await
        };
        let models = match list.await {
            Ok(list) => list.models,
            Err(error) => {
                tracing::warn!(error = %error.without_url(), "gemini error");
                return Vec::new();
            }
        };
        let mut names: Vec<String> = models
            .into_iter()
            .filter(|model| {
                let methods = &model.supported_generation_methods;
                methods.iter().any(|method| method == "generateContent")
            })
            .filter_map(|model| model.name.strip_prefix("models/").map(Into::into))
            .filter(|name: &String| name.starts_with("gemini-"))
            .collect();
        names.sort();
        names
    }
}
