# Form Builder SaaS

A powerful SaaS form builder built with Rust (Axum) backend and HTML/JavaScript frontend.

## Features

- **Drag & Drop Form Builder**: Intuitive visual form builder with drag-and-drop functionality
- **Multiple Field Types**: Support for text, email, textarea, select, checkbox, and radio fields
- **Form Management**: Create, edit, delete, and view forms
- **Submission Handling**: Collect and view form submissions
- **Responsive Design**: Mobile-friendly interface using Tailwind CSS
- **Real-time Preview**: Preview forms before publishing
- **Data Persistence**: SQLite database for storing forms and submissions

## Tech Stack

### Backend
- **Rust**: Systems programming language for performance and safety
- **Axum**: Modern, ergonomic web framework
- **SQLx**: Async SQL toolkit with compile-time verification
- **SQLite**: Lightweight, serverless database
- **Tokio**: Asynchronous runtime

### Frontend
- **HTML5**: Semantic markup
- **Tailwind CSS**: Utility-first CSS framework
- **Vanilla JavaScript**: No framework dependencies
- **Font Awesome**: Icon library
- **SortableJS**: Drag-and-drop functionality

## Getting Started

### Prerequisites
- Rust 1.70+ 
- Cargo (included with Rust)

### Installation

1. Clone the repository:
```bash
git clone <repository-url>
cd form-builder-saas
```

2. Install dependencies:
```bash
cargo build
```

3. Run the application:
```bash
cargo run
```

4. Open your browser and navigate to `http://localhost:3000`

## API Endpoints

### Forms
- `GET /api/forms` - List all forms
- `POST /api/forms` - Create a new form
- `GET /api/forms/:id` - Get a specific form
- `PUT /api/forms/:id` - Update a form
- `DELETE /api/forms/:id` - Delete a form

### Submissions
- `GET /api/forms/:id/submissions` - Get form submissions
- `POST /api/forms/:id/submissions` - Submit a form

### Frontend Routes
- `/` - Dashboard (list all forms)
- `/builder` - Form builder interface
- `/form/:id` - View and submit forms

## Project Structure

```
├── src/
│   ├── main.rs          # Main application entry point
│   ├── models.rs        # Data models and structs
│   └── handlers.rs      # HTTP request handlers
├── migrations/
│   └── 001_initial.sql  # Database schema
├── static/
│   ├── index.html       # Dashboard page
│   ├── builder.html     # Form builder page
│   └── form_view.html   # Form view/submissions page
├── Cargo.toml           # Rust dependencies
└── README.md           # This file
```

## Usage

1. **Create a Form**: Navigate to `/builder` or click "Create Form" from the dashboard
2. **Add Fields**: Use the field type buttons to add different input types
3. **Configure Fields**: Click on fields to edit labels, placeholders, requirements, and options
4. **Preview**: Use the preview button to see how the form will look
5. **Save**: Save the form to make it available
6. **Share**: Forms are accessible via their unique URLs
7. **View Submissions**: Check the "Submissions" tab on any form to see collected data

## Field Types

- **Text**: Single-line text input
- **Email**: Email input with validation
- **Textarea**: Multi-line text input
- **Select**: Dropdown selection with custom options
- **Checkbox**: Multiple checkboxes for multi-select
- **Radio**: Radio buttons for single selection

## Database Schema

### Forms Table
- `id`: Unique identifier
- `title`: Form title
- `description`: Optional description
- `fields`: JSON field configuration
- `created_at`: Creation timestamp
- `updated_at`: Last update timestamp

### Form Submissions Table
- `id`: Unique identifier
- `form_id`: Reference to form
- `data`: JSON submission data
- `submitted_at`: Submission timestamp

## Development

### Running in Development Mode
```bash
cargo run
```

### Building for Production
```bash
cargo build --release
```

### Database Migrations
The application automatically runs migrations on startup. Migration files are located in the `migrations/` directory.

## Contributing

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Add tests if applicable
5. Submit a pull request

## License

This project is licensed under the MIT License.

## Future Enhancements

- [ ] User authentication and authorization
- [ ] Form templates
- [ ] Conditional logic
- [ ] File upload support
- [ ] Form analytics
- [ ] CSV export for submissions
- [ ] Form themes and customization
- [ ] API rate limiting
- [ ] Form validation rules
- [ ] Multi-step forms