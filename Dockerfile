# KIPic web sitesi: statik dosyalar, nginx. Dokploy: Build Type "Dockerfile", port 8732.
FROM nginx:1.29-alpine
COPY nginx.conf /etc/nginx/conf.d/default.conf
COPY index.html site.css site.js status.js logo.svg LICENSE /usr/share/nginx/html/
COPY fonts /usr/share/nginx/html/fonts
COPY i18n /usr/share/nginx/html/i18n
EXPOSE 8732
