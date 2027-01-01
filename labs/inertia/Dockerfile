FROM node:24.24.0-alpine AS client
ARG ADAPTER
WORKDIR /client
COPY client/package-${ADAPTER}.json ./package.json
COPY client/package-lock-${ADAPTER}.json ./package-lock.json
RUN npm ci --ignore-scripts --no-audit --no-fund
COPY client/main.js ./
RUN npm run build

FROM composer:2.9.8 AS vendor
ARG ADAPTER
WORKDIR /lab
COPY app/ ./
RUN COMPOSER=composer-${ADAPTER}.json composer install --no-dev --no-interaction --no-progress --no-scripts

FROM php:8.4.29-cli-alpine
WORKDIR /lab
COPY --from=vendor /lab ./
COPY --from=client /client/app.js ./public/app.js
RUN mkdir -p storage/framework/views bootstrap/cache && chown -R www-data storage bootstrap/cache
USER www-data
CMD ["php", "-S", "0.0.0.0:8000", "-t", "public", "public/index.php"]
