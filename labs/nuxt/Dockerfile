FROM node:24.24.0-alpine AS build
ARG NUXT
ENV NUXT_TELEMETRY_DISABLED=1
WORKDIR /lab
COPY app/package-${NUXT}.json ./package.json
COPY app/package-lock-${NUXT}.json ./package-lock.json
RUN npm ci --ignore-scripts --no-audit --no-fund
COPY app/nuxt.config.js ./
COPY app/server ./server
COPY app/app ./app
RUN npm run build

FROM node:24.24.0-alpine
WORKDIR /lab
COPY --from=build /lab/.output ./
USER node
CMD ["node", "server/index.mjs"]
