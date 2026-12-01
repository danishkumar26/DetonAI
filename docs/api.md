# API

## Authentication

- `POST /api/v1/auth/login`
- `POST /api/v1/auth/logout`
- `GET /api/v1/auth/me`

## Samples

- `POST /api/v1/samples`
- `GET /api/v1/samples`
- `GET /api/v1/samples/{id}`
- `GET /api/v1/samples/{id}/metadata`

## Analyses

- `POST /api/v1/analyses`
- `GET /api/v1/analyses`
- `GET /api/v1/analyses/{id}`
- `POST /api/v1/analyses/{id}/cancel`
- `GET /api/v1/analyses/{id}/events`

## AI

- `GET /api/v1/ai/providers`
- `POST /api/v1/ai/providers`
- `POST /api/v1/ai/providers/test`
- `POST /api/v1/ai/analyze`
- `POST /api/v1/ai/chat`
- `GET /api/v1/ai/agents`

## Workers

- `GET /api/v1/workers`
- `POST /api/v1/workers/register`
- `GET /api/v1/workers/{id}`
- `POST /api/v1/workers/{id}/revoke`

## Reports

- `GET /api/v1/reports/{id}`
- `GET /api/v1/reports/{id}/export`

## System

- `GET /api/v1/system/health`
- `GET /api/v1/system/metrics`
- `GET /api/v1/system/workers`

## Implementation requirements

Authentication, authorization, input validation, rate limiting, pagination, structured errors, request IDs, audit logging, OpenAPI, WebSockets or SSE.

OpenAPI specification is generated from the Axum route definitions.
