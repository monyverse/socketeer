FROM golang:1.20-alpine AS builder

RUN apk update && apk add --no-cache curl

ARG KAIGARA_VERSION=v1.0.34
# Install Kaigara
RUN curl -Lso /usr/bin/kaigara https://github.com/openware/kaigara/releases/download/${KAIGARA_VERSION}/kaigara \
  && chmod +x /usr/bin/kaigara

WORKDIR /build
ENV CGO_ENABLED=0 \
  GOOS=linux \
  GOARCH=amd64

COPY go.mod go.sum ./
RUN go mod download

COPY . .
RUN go build -ldflags="-s -w" ./cmd/socketeer


FROM alpine:3.18

RUN apk add --no-cache ca-certificates curl
WORKDIR /app
COPY --from=builder /build/socketeer ./
COPY --from=builder /usr/bin/kaigara /usr/bin/kaigara
RUN mkdir -p /app/config

EXPOSE 8081 4242

CMD ["./socketeer"]
