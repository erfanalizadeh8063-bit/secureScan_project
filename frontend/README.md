# SecuraScan frontend

React, TypeScript, Vite, and Tailwind interface for the SecuraScan HTTP-analysis MVP.

The primary UI submits a single authorized URL, polls the persisted scan state,
and displays focused header and HTML findings. Crawling, subdomain discovery,
penetration testing, and comprehensive vulnerability detection are not implemented.

## Run locally

```bash
npm ci
npm run dev
```

Set `VITE_API_BASE` in a local `.env` file; see `.env.example`.

Routes:

- `/` scan form and live status updates
- `/results` findings list
- `/history` persisted scan history
- `/dashboard` scan dashboard
- `/login` and `/register` credential-verification UI
