#!/bin/bash
# OpenDPP — Setup do Web GUI na porta 443 (HTTPS)
# Executa como root. Configura nginx + TLS + firewalld + reverse proxy para a API Go.
# Padrão definitivo: https://<IP>:443 sempre (redirect de HTTP 80 para HTTPS 443).

set -euo pipefail

IP="${OPENDPP_IP:-10.124.10.120}"
NGINX_CONF_DIR="/etc/nginx"
CERT_DIR="/etc/pki/tls"
UI_DIST="/usr/share/nginx/opendpp-ui"

echo "==> [1/6] Instalando dependências (nginx)"
if ! command -v nginx >/dev/null 2>&1; then
  if command -v dnf >/dev/null 2>&1; then dnf install -y nginx; fi
  if command -v apt-get >/dev/null 2>&1; then apt-get update && apt-get install -y nginx; fi
fi

echo "==> [2/6] Gerando certificados TLS auto-assinados para $IP"
mkdir -p "$CERT_DIR/certs" "$CERT_DIR/private"
openssl req -x509 -nodes -days 365 -newkey rsa:2048 \
  -keyout "$CERT_DIR/private/opendpp.key" \
  -out "$CERT_DIR/certs/opendpp.crt" \
  -subj "/CN=$IP/O=OpenDPP/C=BR" \
  -addext "subjectAltName=IP:$IP,DNS:$IP" 2>/dev/null
chmod 600 "$CERT_DIR/private/opendpp.key"
chmod 644 "$CERT_DIR/certs/opendpp.crt"

echo "==> [3/6] Copiando configuração do nginx"
cp deployments/nginx/nginx.conf "$NGINX_CONF_DIR/nginx.conf"
mkdir -p "$NGINX_CONF_DIR/conf.d"
cp deployments/nginx/conf.d/opendpp.conf "$NGINX_CONF_DIR/conf.d/opendpp.conf"
rm -f "$NGINX_CONF_DIR/conf.d/default.conf"

echo "==> [4/6] Fazendo build do frontend e instalando em $UI_DIST"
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

echo "==> [5/6] Liberando portas 80/443 no firewalld (zona public)"
if command -v firewall-cmd >/dev/null 2>&1; then
  ZONE=$(firewall-cmd --get-zone-of-interface=$(ip route get 1.1.1.1 2>/dev/null | awk '{print $5; exit}') 2>/dev/null || echo public)
  firewall-cmd --zone=$ZONE --add-service=http --add-service=https
  firewall-cmd --zone=$ZONE --add-service=http --add-service=https --permanent
  firewall-cmd --reload
else
  echo "AVISO: firewalld não encontrado. Libere manualmente as portas 80/tcp e 443/tcp."
fi

echo "==> [6/6] Validando e (re)iniciando o nginx via systemd"
nginx -t
systemctl enable nginx 2>/dev/null || true
if systemctl is-active --quiet nginx 2>/dev/null; then
  systemctl restart nginx
else
  systemctl start nginx
fi

echo ""
echo "============================================================"
echo "  OpenDPP Web GUI rodando em: https://$IP:443"
echo "  Redirect: http://$IP:80  ->  https://$IP:443"
echo "  API reverse proxy: https://$IP:443/api -> http://127.0.0.1:8084"
echo "  firewalld zona: $(firewall-cmd --get-zone-of-interface=$(ip route get 1.1.1.1 2>/dev/null | awk '{print $5; exit}') 2>/dev/null || echo public)"
echo "============================================================"
