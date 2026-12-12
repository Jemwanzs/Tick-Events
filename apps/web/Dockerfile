# Build from the repository root: docker build -f apps/web/Dockerfile -t tickevents-web .
FROM node:24.24.0-bookworm-slim AS build
WORKDIR /src
COPY package.json package-lock.json ./
COPY apps/web/package.json apps/web/
COPY tests/e2e/package.json tests/e2e/
RUN npm ci --ignore-scripts
COPY apps/web apps/web
COPY assets/brand/provisional assets/brand/provisional
RUN npm run build

FROM caddy:2.11.9-alpine
COPY apps/web/Caddyfile /etc/caddy/Caddyfile
COPY --from=build /src/apps/web/dist /srv
USER nobody
EXPOSE 8080
