#!/bin/bash
set -eux
if ! id atomic >/dev/null 2>&1; then
  adduser --disabled-password --gecos "" atomic
fi
usermod -aG sudo atomic
printf 'atomic ALL=(ALL) NOPASSWD:ALL\n' > /etc/sudoers.d/atomic
chmod 440 /etc/sudoers.d/atomic
cat > /etc/wsl.conf << 'EOF'
[boot]
systemd=true
[user]
default=atomic
EOF
nvidia-smi -L || true
