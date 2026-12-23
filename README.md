# Workflow Builder

A scalable workflow creation software that allows users to design and automate complex workflows through a drag-and-drop interface.

## Features

- Drag-and-drop workflow editor with a blank workspace
- Modular elements with inputs and outputs
- Extensive library of integration elements:
  - LLM providers (OpenAI, Claude, Google)
  - MCP servers
  - AI agents
  - External integrations (Zapier, n8n)
  - Communication providers (Email, WhatsApp)
- Flow control elements (If-else, loops, timers)
- Clean, minimal UI built with React, TypeScript, and TailwindCSS
- Robust authentication system
- Secure storage for API keys and confidential data
- Subscription-based pricing model

## Architecture

### Backend
- Rust for high-performance API and workflow execution engine
- PostgreSQL for structured data (users, workflows, subscriptions)
- MongoDB for unstructured data (workflow states, custom data)
- S3-compatible storage for file uploads
- Redis for caching and job queuing

### Frontend
- React with TypeScript
- TailwindCSS for styling
- React Flow for workflow visualization and interaction

## Project Structure

```
workflow-builder/
├── backend/                 # Rust backend
│   ├── src/                 # Source code
│   ├── Cargo.toml           # Rust dependencies
│   └── ...
├── frontend/                # React frontend
│   ├── src/                 # Source code
│   ├── public/              # Static assets
│   ├── package.json         # Node.js dependencies
│   └── ...
├── docker/                  # Docker configuration
│   ├── docker-compose.yml   # Service definitions
│   └── ...
└── docs/                    # Documentation
```

## Getting Started

### Prerequisites

- Docker and Docker Compose
- Node.js (v14 or later)
- npm (v6 or later)
- Rust (for backend development)

### Running the Application

1. Clone the repository:
   ```bash
   git clone https://github.com/nkitan/workflow-builder.git
   cd workflow-builder
   ```

2. Run the application using one of the provided scripts:

   **Full Application (Services + Frontend)**
   ```bash
   ./run.sh
   ```

   This script will:
   - Start the required services (PostgreSQL, MongoDB, Redis, MinIO) using Docker Compose
   - Set up the MinIO bucket for file storage
   - Install frontend dependencies and start the React development server
   - Print instructions for the backend (which would be built and run in a real scenario)

   **Services Only**
   ```bash
   ./scripts/start-services.sh
   ```

   This script will only start the backend services without the frontend, which is useful for development.

   **Frontend Only**
   ```bash
   ./scripts/start-frontend.sh
   ```

   This script will only start the React frontend application, which is useful if you already have the services running.

   **Stop All Services**
   ```bash
   ./scripts/stop-services.sh
   ```

   This script will stop all Docker services when you're done working with the application.

3. Access the application:
   - Frontend: http://localhost:3000
   - Backend API: http://localhost:8080/api (when implemented)
   - MinIO Console: http://localhost:9001 (login with workflow_user/workflow_password)
   - PostgreSQL: localhost:5432 (workflow_user/workflow_password)
   - MongoDB: localhost:27017 (workflow_user/workflow_password)
   - Redis: localhost:6379

### Development

#### Frontend

```bash
cd frontend
npm install
npm start
```

#### Backend

```bash
cd backend
cp .env.example .env  # or export DATABASE_URL / JWT_SECRET / REDIS_URL / MONGODB_URI
sqlx database create && sqlx migrate run --source migrations
cargo test
cargo run
```

Configuration is read from environment variables (see `backend/src/config.rs`):
`POSTGRES_URL`, `MONGODB_URL`, `REDIS_URL`, `S3_ACCESS_KEY`, `S3_SECRET_KEY`, and
`JWT_SECRET` (32+ characters) are required; `SERVER_HOST`, `SERVER_PORT`,
`FRONTEND_URL`, `S3_ENDPOINT`, `S3_REGION`, `S3_BUCKET`, and `TOKEN_EXPIRATION`
have sensible defaults. The PostgreSQL schema lives in `backend/migrations/`;
workflow definitions, executions, integration credentials, and metadata are
stored in MongoDB. Never commit real credentials or `.env` files.

#### Tests

```bash
cd backend && cargo test        # unit tests for auth, validation, graph, and executor logic
cd frontend && npm test         # React test runner
```

## License

MIT License

Copyright (c) 2023 nkitan

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.