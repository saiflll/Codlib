# NyxEdit Server (Docker)

Jalankan NyxEdit sebagai headless server — akses GUI lewat browser (noVNC), bisa di-tunnel Cloudflare, ala code-server.

## Build & Run

```bash
cd docker
docker compose up -d --build
```

Buka browser: `http://SERVER_IP:6080/vnc.html` (password: `changeme`, bisa diubah via `NOVNC_PASSWORD`).

## Expose via Cloudflare Tunnel

```bash
cloudflared tunnel --url http://localhost:6080
```

Buka URL `https://xxx.trycloudflare.com/vnc.html`.

## Konfigurasi

| Variable | Default | Keterangan |
| --- | --- | --- |
| `NOVNC_PASSWORD` | kosong (tanpa password) | Password akses noVNC |
| `NYXEDIT_RES` | `1400x900x24` | Resolusi Xvfb |

Volume `nyxedit-work` menyimpan workspace NyxEdit agar persisten.
