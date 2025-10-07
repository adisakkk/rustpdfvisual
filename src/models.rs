use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use chrono::{DateTime, Utc};

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct User {
    pub id: String,
    pub email: String,
    pub password_hash: String,
    pub name: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct Form {
    pub id: String,
    pub user_id: String,
    pub title: String,
    pub description: Option<String>,
    pub fields: String, // JSON string
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct FormSubmission {
    pub id: String,
    pub form_id: String,
    pub data: String, // JSON string
    pub submitted_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct FormField {
    pub id: String,
    pub type_: String, // "text", "email", "textarea", "select", "checkbox", "radio"
    pub label: String,
    pub placeholder: Option<String>,
    pub required: bool,
    pub options: Option<Vec<String>>, // For select, radio, checkbox
    pub validation: Option<ValidationRules>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ValidationRules {
    pub min_length: Option<usize>,
    pub max_length: Option<usize>,
    pub pattern: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CreateUserRequest {
    pub name: String,
    pub email: String,
    pub password: String,
}

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Serialize)]
pub struct AuthResponse {
    pub token: String,
    pub user: UserInfo,
}

#[derive(Debug, Serialize)]
pub struct UserInfo {
    pub id: String,
    pub email: String,
    pub name: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateFormRequest {
    pub title: String,
    pub description: Option<String>,
    pub fields: Vec<FormField>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateFormRequest {
    pub title: Option<String>,
    pub description: Option<String>,
    pub fields: Option<Vec<FormField>>,
}

#[derive(Debug, Deserialize)]
pub struct SubmitFormRequest {
    pub data: std::collections::HashMap<String, serde_json::Value>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Claims {
    pub sub: String, // user id
    pub email: String,
    pub name: String,
    pub exp: usize, // expiration time
}

// PDF Template Models
#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct PdfTemplate {
    pub id: String,
    pub form_id: String,
    pub original_filename: String,
    pub pdf_data: String, // Base64 encoded PDF
    pub field_mappings: String, // JSON string of field mappings
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PdfFieldMapping {
    pub form_field_id: String,
    pub pdf_field_name: String,
    pub pdf_field_type: String, // "text", "checkbox", etc.
    pub x: Option<f64>, // X coordinate on PDF
    pub y: Option<f64>, // Y coordinate on PDF
    pub width: Option<f64>, // Field width
    pub height: Option<f64>, // Field height
}

#[derive(Debug, Deserialize)]
pub struct UploadPdfRequest {
    pub form_id: String,
    pub filename: String,
    pub pdf_data: String, // Base64 encoded
}

#[derive(Debug, Deserialize)]
pub struct CreatePdfTemplateRequest {
    pub form_id: String,
    pub original_filename: String,
    pub pdf_data: String,
    pub field_mappings: Vec<PdfFieldMapping>,
}

#[derive(Debug, Serialize)]
pub struct ExtractedPdfField {
    pub name: String,
    pub field_type: String,
    pub page: usize,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

#[derive(Debug, Serialize)]
pub struct PdfTemplateResponse {
    pub id: String,
    pub form_id: String,
    pub original_filename: String,
    pub field_mappings: Vec<PdfFieldMapping>,
    pub extracted_fields: Vec<ExtractedPdfField>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct GeneratedPdfResponse {
    pub pdf_data: String, // Base64 encoded filled PDF
    pub filename: String,
}

// PDF Form Builder Models
#[derive(Debug, Deserialize)]
pub struct SavePdfFormRequest {
    pub title: String,
    pub description: Option<String>,
    pub fields: Vec<FormField>,
    pub pdf_template: Option<PdfTemplateData>,
}

#[derive(Debug, Deserialize)]
pub struct PdfTemplateData {
    pub filename: String,
    pub pdf_data: String, // Base64 encoded
    pub field_mappings: Vec<PdfFieldMapping>,
    pub visual_field_positions: Option<std::collections::HashMap<String, VisualFieldPosition>>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct VisualFieldPosition {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

#[derive(Debug, Serialize)]
pub struct PdfFormResponse {
    pub id: String,
    pub title: String,
    pub description: Option<String>,
    pub fields: Vec<FormField>,
    pub pdf_template: Option<PdfTemplateResponse>,
    pub created_at: DateTime<Utc>,
}

impl From<User> for UserInfo {
    fn from(user: User) -> Self {
        UserInfo {
            id: user.id,
            email: user.email,
            name: user.name,
        }
    }
}