# Build from the repository root: docker build -t tickevents-backend backend
FROM rust:1.96.1-slim-bookworm AS build
WORKDIR /src
COPY . .
ENV SQLX_OFFLINE=true
RUN cargo build --release --locked --bin tickevents

# No shell or package manager, and a user without root rights.
FROM gcr.io/distroless/cc-debian12:nonroot
COPY --from=build /src/target/release/tickevents /usr/local/bin/tickevents
USER nonroot
EXPOSE 8080
ENTRYPOINT ["/usr/local/bin/tickevents"]
CMD ["api"]
