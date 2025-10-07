use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::Json,
};
use serde_json::{json, Value};
use sqlx;
use uuid::Uuid;
use chrono::Utc;

use crate::models::*;
use crate::auth::{hash_password, verify_password, create_auth_response, CurrentUser};
use crate::pdf_processor::PdfProcessor;
use crate::AppState;

// Authentication handlers
pub async fn register(
    State(state): State<AppState>,
    Json(payload): Json<CreateUserRequest>,
) -> Result<Json<AuthResponse>, StatusCode> {
    // Check if user already exists
    let existing_user = sqlx::query_as::<_, User>(
        "SELECT id, email, password_hash, name, created_at, updated_at FROM users WHERE email = ?"
    )
    .bind(&payload.email)
    .fetch_optional(&state.db)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    if existing_user.is_some() {
        return Err(StatusCode::CONFLICT);
    }

    // Hash password
    let password_hash = hash_password(&payload.password)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    // Create user
    let id = Uuid::new_v4().to_string();
    let now = Utc::now();

    let user = sqlx::query_as::<_, User>(
        r#"
        INSERT INTO users (id, email, password_hash, name, created_at, updated_at)
        VALUES (?, ?, ?, ?, ?, ?)
        RETURNING id, email, password_hash, name, created_at, updated_at
        "#
    )
    .bind(&id)
    .bind(&payload.email)
    .bind(&password_hash)
    .bind(&payload.name)
    .bind(now)
    .bind(now)
    .fetch_one(&state.db)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let auth_response = create_auth_response(user)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(auth_response))
}

pub async fn login(
    State(state): State<AppState>,
    Json(payload): Json<LoginRequest>,
) -> Result<Json<AuthResponse>, StatusCode> {
    let user = sqlx::query_as::<_, User>(
        "SELECT id, email, password_hash, name, created_at, updated_at FROM users WHERE email = ?"
    )
    .bind(&payload.email)
    .fetch_one(&state.db)
    .await
    .map_err(|_| StatusCode::UNAUTHORIZED)?;

    let is_valid = verify_password(&payload.password, &user.password_hash)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    if !is_valid {
        return Err(StatusCode::UNAUTHORIZED);
    }

    let auth_response = create_auth_response(user)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(auth_response))
}

pub async fn get_current_user(
    current_user: CurrentUser,
) -> Result<Json<UserInfo>, StatusCode> {
    let user_info = UserInfo {
        id: current_user.user_id.clone(),
        email: current_user.email.clone(),
        name: current_user.name.clone(),
    };

    Ok(Json(user_info))
}

// Form handlers (updated to include user authentication)
pub async fn get_forms(
    current_user: CurrentUser,
    State(state): State<AppState>,
) -> Result<Json<Vec<Form>>, StatusCode> {
    let forms = sqlx::query_as::<_, Form>(
        "SELECT id, user_id, title, description, fields, created_at, updated_at FROM forms WHERE user_id = ? ORDER BY created_at DESC"
    )
    .bind(&current_user.user_id)
    .fetch_all(&state.db)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(forms))
}

pub async fn get_form(
    current_user: CurrentUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Form>, StatusCode> {
    let form = sqlx::query_as::<_, Form>(
        "SELECT id, user_id, title, description, fields, created_at, updated_at FROM forms WHERE id = ? AND user_id = ?"
    )
    .bind(&id)
    .bind(&current_user.user_id)
    .fetch_one(&state.db)
    .await
    .map_err(|_| StatusCode::NOT_FOUND)?;

    Ok(Json(form))
}

pub async fn create_form(
    current_user: CurrentUser,
    State(state): State<AppState>,
    Json(payload): Json<CreateFormRequest>,
) -> Result<Json<Form>, StatusCode> {
    let id = Uuid::new_v4().to_string();
    let now = Utc::now();
    let fields_json = serde_json::to_string(&payload.fields).unwrap();

    let form = sqlx::query_as::<_, Form>(
        r#"
        INSERT INTO forms (id, user_id, title, description, fields, created_at, updated_at)
        VALUES (?, ?, ?, ?, ?, ?, ?)
        RETURNING id, user_id, title, description, fields, created_at, updated_at
        "#
    )
    .bind(&id)
    .bind(&current_user.user_id)
    .bind(&payload.title)
    .bind(&payload.description)
    .bind(&fields_json)
    .bind(now)
    .bind(now)
    .fetch_one(&state.db)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(form))
}

pub async fn update_form(
    current_user: CurrentUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<UpdateFormRequest>,
) -> Result<Json<Form>, StatusCode> {
    let now = Utc::now();

    let form = if let Some(title) = payload.title {
        if let Some(fields) = payload.fields {
            let fields_json = serde_json::to_string(&fields).unwrap();
            sqlx::query_as::<_, Form>(
                r#"
                UPDATE forms SET title = ?, fields = ?, updated_at = ?
                WHERE id = ? AND user_id = ?
                RETURNING id, user_id, title, description, fields, created_at, updated_at
                "#
            )
            .bind(&title)
            .bind(&fields_json)
            .bind(now)
            .bind(&id)
            .bind(&current_user.user_id)
            .fetch_one(&state.db)
            .await
            .map_err(|_| StatusCode::NOT_FOUND)?
        } else {
            sqlx::query_as::<_, Form>(
                r#"
                UPDATE forms SET title = ?, updated_at = ?
                WHERE id = ? AND user_id = ?
                RETURNING id, user_id, title, description, fields, created_at, updated_at
                "#
            )
            .bind(&title)
            .bind(now)
            .bind(&id)
            .bind(&current_user.user_id)
            .fetch_one(&state.db)
            .await
            .map_err(|_| StatusCode::NOT_FOUND)?
        }
    } else {
        return Err(StatusCode::BAD_REQUEST);
    };

    Ok(Json(form))
}

pub async fn delete_form(
    current_user: CurrentUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<StatusCode, StatusCode> {
    let result = sqlx::query("DELETE FROM forms WHERE id = ? AND user_id = ?")
        .bind(&id)
        .bind(&current_user.user_id)
        .execute(&state.db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    if result.rows_affected() == 0 {
        return Err(StatusCode::NOT_FOUND);
    }

    Ok(StatusCode::NO_CONTENT)
}

pub async fn get_form_submissions(
    current_user: CurrentUser,
    State(state): State<AppState>,
    Path(form_id): Path<String>,
) -> Result<Json<Vec<FormSubmission>>, StatusCode> {
    // First verify the form belongs to the user
    let form_exists = sqlx::query("SELECT id FROM forms WHERE id = ? AND user_id = ?")
        .bind(&form_id)
        .bind(&current_user.user_id)
        .fetch_optional(&state.db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    if form_exists.is_none() {
        return Err(StatusCode::NOT_FOUND);
    }

    let submissions = sqlx::query_as::<_, FormSubmission>(
        "SELECT id, form_id, data, submitted_at FROM form_submissions WHERE form_id = ? ORDER BY submitted_at DESC"
    )
    .bind(&form_id)
    .fetch_all(&state.db)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(submissions))
}

pub async fn submit_form(
    State(state): State<AppState>,
    Path(form_id): Path<String>,
    Json(payload): Json<SubmitFormRequest>,
) -> Result<Json<FormSubmission>, StatusCode> {
    // Verify form exists (public endpoint)
    let form_exists = sqlx::query("SELECT id FROM forms WHERE id = ?")
        .bind(&form_id)
        .fetch_optional(&state.db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    if form_exists.is_none() {
        return Err(StatusCode::NOT_FOUND);
    }

    let id = Uuid::new_v4().to_string();
    let now = Utc::now();
    let data_json = serde_json::to_string(&payload.data).unwrap();

    let submission = sqlx::query_as::<_, FormSubmission>(
        r#"
        INSERT INTO form_submissions (id, form_id, data, submitted_at)
        VALUES (?, ?, ?, ?)
        RETURNING id, form_id, data, submitted_at
        "#
    )
    .bind(&id)
    .bind(&form_id)
    .bind(&data_json)
    .bind(now)
    .fetch_one(&state.db)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(submission))
}

// Public form view (no auth required)
pub async fn get_public_form(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Form>, StatusCode> {
    let form = sqlx::query_as::<_, Form>(
        "SELECT id, user_id, title, description, fields, created_at, updated_at FROM forms WHERE id = ?"
    )
    .bind(&id)
    .fetch_one(&state.db)
    .await
    .map_err(|_| StatusCode::NOT_FOUND)?;

    Ok(Json(form))
}

// PDF Template handlers
pub async fn upload_pdf_template(
    current_user: CurrentUser,
    State(state): State<AppState>,
    Json(payload): Json<UploadPdfRequest>,
) -> Result<Json<PdfTemplateResponse>, StatusCode> {
    // Verify form belongs to user
    let form_exists = sqlx::query("SELECT id FROM forms WHERE id = ? AND user_id = ?")
        .bind(&payload.form_id)
        .bind(&current_user.user_id)
        .fetch_optional(&state.db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    if form_exists.is_none() {
        return Err(StatusCode::NOT_FOUND);
    }

    // Validate PDF
    let pdf_processor = PdfProcessor::new();
    if !pdf_processor.validate_pdf(&payload.pdf_data).map_err(|_| StatusCode::BAD_REQUEST)? {
        return Err(StatusCode::BAD_REQUEST);
    }

    // Extract PDF fields
    let extracted_fields = pdf_processor.extract_pdf_fields(&payload.pdf_data)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    // Create PDF template with empty mappings initially
    let id = Uuid::new_v4().to_string();
    let now = Utc::now();
    let empty_mappings = "[]"; // JSON array

    let pdf_template = sqlx::query_as::<_, PdfTemplate>(
        r#"
        INSERT INTO pdf_templates (id, form_id, original_filename, pdf_data, field_mappings, created_at, updated_at)
        VALUES (?, ?, ?, ?, ?, ?, ?)
        RETURNING id, form_id, original_filename, pdf_data, field_mappings, created_at, updated_at
        "#
    )
    .bind(&id)
    .bind(&payload.form_id)
    .bind(&payload.filename)
    .bind(&payload.pdf_data)
    .bind(empty_mappings)
    .bind(now)
    .bind(now)
    .fetch_one(&state.db)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let response = PdfTemplateResponse {
        id: pdf_template.id,
        form_id: pdf_template.form_id,
        original_filename: pdf_template.original_filename,
        field_mappings: vec![],
        extracted_fields,
        created_at: pdf_template.created_at,
    };

    Ok(Json(response))
}

pub async fn update_pdf_field_mappings(
    current_user: CurrentUser,
    State(state): State<AppState>,
    Path(template_id): Path<String>,
    Json(payload): Json<Vec<PdfFieldMapping>>,
) -> Result<Json<PdfTemplateResponse>, StatusCode> {
    // Verify PDF template belongs to user
    let _pdf_template = sqlx::query_as::<_, PdfTemplate>(
        r#"
        SELECT pt.id, pt.form_id, pt.original_filename, pt.pdf_data, pt.field_mappings, pt.created_at, pt.updated_at
        FROM pdf_templates pt
        JOIN forms f ON pt.form_id = f.id
        WHERE pt.id = ? AND f.user_id = ?
        "#
    )
    .bind(&template_id)
    .bind(&current_user.user_id)
    .fetch_one(&state.db)
    .await
    .map_err(|_| StatusCode::NOT_FOUND)?;

    // Update field mappings
    let now = Utc::now();
    let mappings_json = serde_json::to_string(&payload).unwrap();

    let updated_template = sqlx::query_as::<_, PdfTemplate>(
        r#"
        UPDATE pdf_templates SET field_mappings = ?, updated_at = ?
        WHERE id = ?
        RETURNING id, form_id, original_filename, pdf_data, field_mappings, created_at, updated_at
        "#
    )
    .bind(&mappings_json)
    .bind(now)
    .bind(&template_id)
    .fetch_one(&state.db)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    // Extract PDF fields again for response
    let pdf_processor = PdfProcessor::new();
    let extracted_fields = pdf_processor.extract_pdf_fields(&updated_template.pdf_data)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let response = PdfTemplateResponse {
        id: updated_template.id,
        form_id: updated_template.form_id,
        original_filename: updated_template.original_filename,
        field_mappings: payload,
        extracted_fields,
        created_at: updated_template.created_at,
    };

    Ok(Json(response))
}

pub async fn get_pdf_template(
    current_user: CurrentUser,
    State(state): State<AppState>,
    Path(template_id): Path<String>,
) -> Result<Json<PdfTemplateResponse>, StatusCode> {
    // Get PDF template with user verification
    let pdf_template = sqlx::query_as::<_, PdfTemplate>(
        r#"
        SELECT pt.id, pt.form_id, pt.original_filename, pt.pdf_data, pt.field_mappings, pt.created_at, pt.updated_at
        FROM pdf_templates pt
        JOIN forms f ON pt.form_id = f.id
        WHERE pt.id = ? AND f.user_id = ?
        "#
    )
    .bind(&template_id)
    .bind(&current_user.user_id)
    .fetch_one(&state.db)
    .await
    .map_err(|_| StatusCode::NOT_FOUND)?;

    // Parse field mappings
    let field_mappings: Vec<PdfFieldMapping> = serde_json::from_str(&pdf_template.field_mappings)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    // Extract PDF fields
    let pdf_processor = PdfProcessor::new();
    let extracted_fields = pdf_processor.extract_pdf_fields(&pdf_template.pdf_data)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let response = PdfTemplateResponse {
        id: pdf_template.id,
        form_id: pdf_template.form_id,
        original_filename: pdf_template.original_filename,
        field_mappings,
        extracted_fields,
        created_at: pdf_template.created_at,
    };

    Ok(Json(response))
}

pub async fn generate_filled_pdf(
    State(state): State<AppState>,
    Path(submission_id): Path<String>,
) -> Result<Json<GeneratedPdfResponse>, StatusCode> {
    // Get form submission
    let submission = sqlx::query_as::<_, FormSubmission>(
        "SELECT id, form_id, data, submitted_at FROM form_submissions WHERE id = ?"
    )
    .bind(&submission_id)
    .fetch_one(&state.db)
    .await
    .map_err(|_| StatusCode::NOT_FOUND)?;

    // Get PDF template for this form
    let pdf_template = sqlx::query_as::<_, PdfTemplate>(
        "SELECT id, form_id, original_filename, pdf_data, field_mappings, created_at, updated_at FROM pdf_templates WHERE form_id = ?"
    )
    .bind(&submission.form_id)
    .fetch_one(&state.db)
    .await
    .map_err(|_| StatusCode::NOT_FOUND)?;

    // Parse form data and field mappings
    let form_data: std::collections::HashMap<String, serde_json::Value> = 
        serde_json::from_str(&submission.data)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    // Parse enhanced template data
    let template_data: serde_json::Value = 
        serde_json::from_str(&pdf_template.field_mappings)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let field_mappings: Vec<PdfFieldMapping> = 
        serde_json::from_value(template_data.get("field_mappings").cloned().unwrap_or(serde_json::Value::Array(vec![])))
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    // Extract visual field positions if available
    let _visual_positions: Option<std::collections::HashMap<String, crate::models::VisualFieldPosition>> = 
        template_data.get("visual_field_positions")
            .and_then(|v| serde_json::from_value(v.clone()).ok());

    println!("Generating PDF with {} field mappings", field_mappings.len());
    for mapping in &field_mappings {
        println!("Mapping: field_id={}, pdf_field={}, coords=({:?}, {:?})", 
                mapping.form_field_id, mapping.pdf_field_name, mapping.x, mapping.y);
    }

    // Generate filled PDF
    let pdf_processor = PdfProcessor::new();
    let filled_pdf = pdf_processor.generate_filled_pdf(
        &pdf_template.pdf_data,
        &field_mappings,
        &form_data,
    )
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(filled_pdf))
}

pub async fn get_form_pdf_templates(
    current_user: CurrentUser,
    State(state): State<AppState>,
    Path(form_id): Path<String>,
) -> Result<Json<Vec<PdfTemplateResponse>>, StatusCode> {
    // Verify form belongs to user
    let form_exists = sqlx::query("SELECT id FROM forms WHERE id = ? AND user_id = ?")
        .bind(&form_id)
        .bind(&current_user.user_id)
        .fetch_optional(&state.db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    if form_exists.is_none() {
        return Err(StatusCode::NOT_FOUND);
    }

    // Get PDF templates
    let pdf_templates = sqlx::query_as::<_, PdfTemplate>(
        "SELECT id, form_id, original_filename, pdf_data, field_mappings, created_at, updated_at FROM pdf_templates WHERE form_id = ?"
    )
    .bind(&form_id)
    .fetch_all(&state.db)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let pdf_processor = PdfProcessor::new();
    let mut responses = Vec::new();

    for template in pdf_templates {
        let field_mappings: Vec<PdfFieldMapping> = serde_json::from_str(&template.field_mappings)
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

        let extracted_fields = pdf_processor.extract_pdf_fields(&template.pdf_data)
            .await
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

        responses.push(PdfTemplateResponse {
            id: template.id,
            form_id: template.form_id,
            original_filename: template.original_filename,
            field_mappings,
            extracted_fields,
            created_at: template.created_at,
        });
    }

    Ok(Json(responses))
}

// PDF Form Builder API endpoints
pub async fn save_pdf_form(
    current_user: CurrentUser,
    State(state): State<AppState>,
    Json(payload): Json<SavePdfFormRequest>,
) -> Result<Json<Form>, StatusCode> {
    let id = Uuid::new_v4().to_string();
    let now = Utc::now();
    let fields_json = serde_json::to_string(&payload.fields).unwrap();

    let form = sqlx::query_as::<_, Form>(
        r#"
        INSERT INTO forms (id, user_id, title, description, fields, created_at, updated_at)
        VALUES (?, ?, ?, ?, ?, ?, ?)
        RETURNING id, user_id, title, description, fields, created_at, updated_at
        "#
    )
    .bind(&id)
    .bind(&current_user.user_id)
    .bind(&payload.title)
    .bind(&payload.description)
    .bind(&fields_json)
    .bind(now)
    .bind(now)
    .fetch_one(&state.db)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    // If PDF template is included, save it
    if let Some(pdf_template) = payload.pdf_template {
        let template_id = Uuid::new_v4().to_string();
        let mappings_json = serde_json::to_string(&pdf_template.field_mappings).unwrap();
        
        // Create enhanced template data including visual positions
        let template_data = json!({
            "field_mappings": pdf_template.field_mappings,
            "visual_field_positions": pdf_template.visual_field_positions
        });
        let template_data_json = serde_json::to_string(&template_data).unwrap();

        sqlx::query(
            r#"
            INSERT INTO pdf_templates (id, form_id, original_filename, pdf_data, field_mappings, created_at, updated_at)
            VALUES (?, ?, ?, ?, ?, ?, ?)
            "#
        )
        .bind(&template_id)
        .bind(&id)
        .bind(&pdf_template.filename)
        .bind(&pdf_template.pdf_data)
        .bind(&template_data_json)
        .bind(now)
        .bind(now)
        .execute(&state.db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    }

    Ok(Json(form))
}

pub async fn update_pdf_form(
    current_user: CurrentUser,
    State(state): State<AppState>,
    Path(form_id): Path<String>,
    Json(payload): Json<SavePdfFormRequest>,
) -> Result<Json<Form>, StatusCode> {
    let now = Utc::now();
    let fields_json = serde_json::to_string(&payload.fields).unwrap();

    // Update form
    let form = sqlx::query_as::<_, Form>(
        r#"
        UPDATE forms SET title = ?, description = ?, fields = ?, updated_at = ?
        WHERE id = ? AND user_id = ?
        RETURNING id, user_id, title, description, fields, created_at, updated_at
        "#
    )
    .bind(&payload.title)
    .bind(&payload.description)
    .bind(&fields_json)
    .bind(now)
    .bind(&form_id)
    .bind(&current_user.user_id)
    .fetch_one(&state.db)
    .await
    .map_err(|_| StatusCode::NOT_FOUND)?;

    // Update or create PDF template if provided
    if let Some(pdf_template) = payload.pdf_template {
        // Check if template already exists
        let existing_template = sqlx::query_as::<_, PdfTemplate>(
            "SELECT id, form_id, original_filename, pdf_data, field_mappings, created_at, updated_at FROM pdf_templates WHERE form_id = ?"
        )
        .bind(&form_id)
        .fetch_optional(&state.db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

        let mappings_json = serde_json::to_string(&pdf_template.field_mappings).unwrap();

        if let Some(template) = existing_template {
            // Update existing template
            sqlx::query(
                r#"
                UPDATE pdf_templates SET original_filename = ?, pdf_data = ?, field_mappings = ?, updated_at = ?
                WHERE id = ?
                "#
            )
            .bind(&pdf_template.filename)
            .bind(&pdf_template.pdf_data)
            .bind(&mappings_json)
            .bind(now)
            .bind(&template.id)
            .execute(&state.db)
            .await
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
        } else {
            // Create new template
            let template_id = Uuid::new_v4().to_string();
            sqlx::query(
                r#"
                INSERT INTO pdf_templates (id, form_id, original_filename, pdf_data, field_mappings, created_at, updated_at)
                VALUES (?, ?, ?, ?, ?, ?, ?)
                "#
            )
            .bind(&template_id)
            .bind(&form_id)
            .bind(&pdf_template.filename)
            .bind(&pdf_template.pdf_data)
            .bind(&mappings_json)
            .bind(now)
            .bind(now)
            .execute(&state.db)
            .await
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
        }
    }

    Ok(Json(form))
}

pub async fn get_pdf_form(
    current_user: CurrentUser,
    State(state): State<AppState>,
    Path(form_id): Path<String>,
) -> Result<Json<PdfFormResponse>, StatusCode> {
    // Get form
    let form = sqlx::query_as::<_, Form>(
        "SELECT id, user_id, title, description, fields, created_at, updated_at FROM forms WHERE id = ? AND user_id = ?"
    )
    .bind(&form_id)
    .bind(&current_user.user_id)
    .fetch_one(&state.db)
    .await
    .map_err(|_| StatusCode::NOT_FOUND)?;

    // Get PDF template if exists
    let pdf_template = sqlx::query_as::<_, PdfTemplate>(
        "SELECT id, form_id, original_filename, pdf_data, field_mappings, created_at, updated_at FROM pdf_templates WHERE form_id = ?"
    )
    .bind(&form_id)
    .fetch_optional(&state.db)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let pdf_template_response = if let Some(template) = pdf_template {
        let field_mappings: Vec<PdfFieldMapping> = serde_json::from_str(&template.field_mappings)
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

        let pdf_processor = PdfProcessor::new();
        let extracted_fields = pdf_processor.extract_pdf_fields(&template.pdf_data)
            .await
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

        Some(PdfTemplateResponse {
            id: template.id,
            form_id: template.form_id,
            original_filename: template.original_filename,
            field_mappings,
            extracted_fields,
            created_at: template.created_at,
        })
    } else {
        None
    };

    let response = PdfFormResponse {
        id: form.id,
        title: form.title,
        description: form.description,
        fields: serde_json::from_str(&form.fields).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?,
        pdf_template: pdf_template_response,
        created_at: form.created_at,
    };

    Ok(Json(response))
}