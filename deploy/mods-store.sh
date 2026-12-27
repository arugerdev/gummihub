#!/bin/bash
# The store of the checked mods, in a new Debian that is used for nothing else.
# Garage only listens to this machine: from outside it is reached through a Cloudflare tunnel.
#
#   mods-store.sh install   Puts everything in place. It can be repeated
#   mods-store.sh tunnel    Asks for the token of the tunnel and starts it
#   mods-store.sh key       Shows what has to be set in the server of the network
#   mods-store.sh state     Says what is running and how much room is left
set -euo pipefail
export PATH=/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin

VERSION=v2.6.0
# There is no published hash: this is the one of the file that was tried.
SHA256=c270bd65431ca32f0b0d5df23bab71e3b64a08517fdf9037968f146ed17c51c7
ADDRESS=https://garagehq.deuxfleurs.fr/_releases/$VERSION/x86_64-unknown-linux-musl/garage
BUCKET=gumminet-mods
KEY=gumminet
TOKEN=/etc/cloudflared/token

stop() { echo "$*" >&2; exit 1; }

garage_ready() {
  for _ in $(seq 60); do
    garage status 2>/dev/null | grep '\[default\]' >/dev/null && return
    sleep 1
  done
  stop "Garage does not start. See: journalctl -u garage"
}

packages() {
  export DEBIAN_FRONTEND=noninteractive
  apt-get update -q
  apt-get install -qy ca-certificates curl nftables openssl unattended-upgrades
  if [ ! -f /etc/apt/sources.list.d/cloudflared.list ]; then
    curl -fsSL https://pkg.cloudflare.com/cloudflare-main.gpg \
      -o /usr/share/keyrings/cloudflare-main.gpg
    echo 'deb [signed-by=/usr/share/keyrings/cloudflare-main.gpg] https://pkg.cloudflare.com/cloudflared any main' \
      > /etc/apt/sources.list.d/cloudflared.list
    apt-get update -q
  fi
  apt-get install -qy cloudflared
}

binary() {
  echo "$SHA256  /usr/local/bin/garage" | sha256sum -c --status 2>/dev/null && return
  local file
  file=$(mktemp)
  curl -fsSL "$ADDRESS" -o "$file"
  echo "$SHA256  $file" | sha256sum -c --status || { rm "$file"; stop "Garage is not the expected file"; }
  install -m 755 "$file" /usr/local/bin/garage
  rm "$file"
}

configure() {
  id garage >/dev/null 2>&1 || useradd --system --home-dir /var/lib/garage --shell /usr/sbin/nologin garage
  id cloudflared >/dev/null 2>&1 || useradd --system --no-create-home --shell /usr/sbin/nologin cloudflared
  # Written once: with another secret the data would not open.
  if [ ! -f /etc/garage.toml ]; then
    install -m 640 -g garage /dev/null /etc/garage.toml
    cat > /etc/garage.toml <<END
metadata_dir = "/var/lib/garage/meta"
data_dir = "/var/lib/garage/data"
# Slower and safer when the power goes off.
db_engine = "sqlite"
metadata_fsync = true
data_fsync = true
metadata_auto_snapshot_interval = "6h"
replication_factor = 1

rpc_bind_addr = "127.0.0.1:3901"
rpc_public_addr = "127.0.0.1:3901"
rpc_secret = "$(openssl rand -hex 32)"

[s3_api]
s3_region = "garage"
api_bind_addr = "127.0.0.1:3900"
END
  fi
  cat > /etc/systemd/system/garage.service <<'END'
[Unit]
Description=Store of the mods
After=network-online.target
Wants=network-online.target

[Service]
User=garage
ExecStart=/usr/local/bin/garage server --single-node
StateDirectory=garage
StateDirectoryMode=0700
Restart=always
RestartSec=5
NoNewPrivileges=true
LimitNOFILE=42000

[Install]
WantedBy=multi-user.target
END
  cat > /etc/systemd/system/cloudflared.service <<END
[Unit]
Description=Tunnel to the store of the mods
After=network-online.target garage.service
Wants=network-online.target
ConditionPathExists=$TOKEN

[Service]
User=cloudflared
ExecStart=/usr/bin/cloudflared --no-autoupdate tunnel --protocol http2 --edge-ip-version 4 run --token-file $TOKEN
Restart=always
RestartSec=5
NoNewPrivileges=true

[Install]
WantedBy=multi-user.target
END
  # If someone got into them, they would not reach the rest of the house.
  cat > /etc/nftables.conf <<'END'
#!/usr/sbin/nft -f
flush ruleset
table inet house {
  chain output {
    type filter hook output priority filter; policy accept;
    meta skuid != { "garage", "cloudflared" } accept
    oifname "lo" accept
    meta l4proto { tcp, udp } th dport 53 accept
    ip daddr { 10.0.0.0/8, 100.64.0.0/10, 169.254.0.0/16, 172.16.0.0/12, 192.168.0.0/16 } drop
    # The computers of the house can also have public IPv6 addresses.
    meta nfproto ipv6 drop
  }
}
END
  systemctl daemon-reload
  systemctl enable nftables garage cloudflared
  systemctl restart nftables
  systemctl restart garage
}

bucket() {
  garage bucket info "$BUCKET" >/dev/null 2>&1 || garage bucket create "$BUCKET" >/dev/null
  garage key info "$KEY" >/dev/null 2>&1 || garage key create "$KEY" >/dev/null
  garage bucket allow --read --write "$BUCKET" --key "$KEY" >/dev/null
}

install_all() {
  [ "$(uname -m)" = x86_64 ] || stop "It needs a 64-bit Intel or AMD processor"
  [ -d /run/systemd/system ] || stop "It needs systemd"
  packages
  binary
  configure
  garage_ready
  bucket
  echo "Ready. What is missing: mods-store.sh tunnel"
}

tunnel() {
  local token
  read -rsp "Token of the tunnel (it is not shown): " token
  echo
  [ -n "$token" ] || stop "There is no token"
  install -d -m 750 -g cloudflared "$(dirname "$TOKEN")"
  install -m 640 -g cloudflared /dev/null "$TOKEN"
  printf %s "$token" > "$TOKEN"
  systemctl restart cloudflared
  sleep 5
  systemctl is-active cloudflared
}

key() {
  echo "GUMMINET_MODS_REGION   garage"
  echo "GUMMINET_MODS_BUCKET   $BUCKET"
  garage key info --show-secret "$KEY" | grep -E '^(Key ID|Secret key)'
}

state() {
  echo "Garage: $(systemctl is-active garage || true)"
  echo "Tunnel: $(systemctl is-active cloudflared || true)"
  df -h --output=size,avail,pcent /var/lib/garage
  garage bucket info "$BUCKET" | grep -iE '^(Size|Objects)' || true
}

[ "$(id -u)" = 0 ] || stop "It has to be run as root"
case "${1:-}" in
  install) install_all ;;
  tunnel) tunnel ;;
  key) key ;;
  state) state ;;
  *) sed -n '5,8s/^# *//p' "$0"; exit 2 ;;
esac
