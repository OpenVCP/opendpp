#!/bin/bash
# OpenDPP — Setup do Web GUI na porta 443 (HTTPS)
# Executa como root. Configura nginx + TLS + reverse proxy para a API Go.

set -euo pipefail

IP="${OPENDPP_IP:-10.124.10.120}"
NGINX_CONF_DIR="/etc/nginx"
CERT_DIR="/etc/pki/tls"
UI_DIST="/usr/share/nginx/opendpp-ui"

echo "==> [1/5] Instalando dependências (nginx)"
if ! command -v nginx >/dev/null 2>&1; then
  if command -v dnf >/dev/null 2>&1; then dnf install -y nginx; fi
  if command -v apt-get >/dev/null 2>&1; then apt-get update && apt-get install -y nginx; fi
fi

echo "==> [2/5] Gerando certificados TLS auto-assinados para $IP"
mkdir -p "$CERT_DIR/certs" "$CERT_DIR/private"
openssl req -x509 -nodes -days 365 -newkey rsa:2048 \
  -keyout "$CERT_DIR/private/opendpp.key" \
  -out "$CERT_DIR/certs/opendpp.crt" \
  -subj "/CN=$IP/O=OpenDPP/C=BR" \
  -addext "subjectAltName=IP:$IP,DNS:$IP" 2>/dev/null
chmod 600 "$CERT_DIR/private/opendpp.key"
chmod 644 "$CERT_DIR/certs/opendpp.crt"

echo "==> [3/5] Copiando configuração do nginx"
cp deployments/nginx/nginx.conf "$NGINX_CONF_DIR/nginx.conf"
mkdir -p "$NGINX_CONF_DIR/conf.d"
cp deployments/nginx/conf.d/opendpp.conf "$NGINX_CONF_DIR/conf.d/opendpp.conf"
rm -f "$NGINX_CONF_DIR/conf.d/default.conf"

echo "==> [4/5] Fazendo build do frontend e instalando em $UI_DIST"
if ! command -v node >/dev/null 2>&1; then
  echo "ERRO: Node.js não encontrado. Instale Node 18+ para buildar o frontend."
  exit 1
fi
cd frontend/openvcp-dpp-ui
npm ci
npm run build
cd ../..
mkdir -p "$UI_DIST"
cp -r frontend/openvcp-dpp-ui/dist/* "$UI_DIST/"

echo "==> [5/5] Validando e (re)iniciando o nginx"
nginx -t
if pgrep -x nginx >/dev/null 2>&1; then
  nginx -s reload
else
  nginx
fi

echo ""
echo "============================================================"
echo "  OpenDPP Web GUI rodando em: https://$IP:443"
echo "  Redirect: http://$IP:80  ->  https://$IP:443"
echo "  API reverse proxy: https://$IP:443/api -> http://127.0.0.1:8084"
echo "============================================================"
