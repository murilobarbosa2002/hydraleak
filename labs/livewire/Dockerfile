FROM composer:2.9.8 AS vendor
ARG LIVEWIRE
WORKDIR /lab
COPY app/ ./
RUN COMPOSER=composer-${LIVEWIRE}.json composer install --no-dev --no-interaction --no-progress --no-scripts

FROM php:8.4.29-cli-alpine
WORKDIR /lab
COPY --from=vendor /lab ./
RUN mkdir -p storage/framework/views bootstrap/cache && chown -R www-data storage bootstrap/cache
USER www-data
CMD ["php", "-S", "0.0.0.0:8000", "-t", "public", "public/index.php"]
