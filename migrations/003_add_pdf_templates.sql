-- Create PDF templates table
CREATE TABLE IF NOT EXISTS pdf_templates (
    id TEXT PRIMARY KEY,
    form_id TEXT NOT NULL,
    original_filename TEXT NOT NULL,
    pdf_data TEXT NOT NULL, -- Base64 encoded PDF
    field_mappings TEXT NOT NULL, -- JSON string of field mappings
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (form_id) REFERENCES forms(id) ON DELETE CASCADE
);

-- Create index for faster lookups
CREATE INDEX IF NOT EXISTS idx_pdf_templates_form_id ON pdf_templates(form_id);