# Image aplikasi
FROM php:8.3-fpm AS base
ARG APP_ENV=production
ENV APP_ENV=${APP_ENV} \
    COMPOSER_ALLOW_SUPERUSER=1
WORKDIR /var/www
COPY composer.json composer.lock ./
RUN apt-get update && apt-get install -y git unzip \
    && composer install --no-dev --prefer-dist
EXPOSE 9000
CMD ["php-fpm"]
