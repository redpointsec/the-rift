# ── Stage 1: build ────────────────────────────────────────────────────────────
FROM node:20-alpine AS builder

WORKDIR /app

# Install dependencies in a separate layer for caching
COPY package.json package-lock.json ./
RUN npm ci

# Build the Vite production bundle
COPY index.html tsconfig.json ./
COPY src/ src/
RUN npm run build

# ── Stage 2: runtime ──────────────────────────────────────────────────────────
FROM nginx:1.27-alpine

# The official nginx image runs envsubst on anything in /etc/nginx/templates/
# and writes the result to /etc/nginx/conf.d/ at container startup.
COPY nginx/default.conf.template /etc/nginx/templates/default.conf.template

COPY --from=builder /app/dist /usr/share/nginx/html

EXPOSE 80

# Default — overridden in docker-compose / ECS task definition.
ENV BACKEND_HOST=localhost
