FROM node:24.24.0-alpine
ENV NEXT_TELEMETRY_DISABLED=1
WORKDIR /lab
COPY app/package.json app/package-lock.json ./
RUN npm ci --ignore-scripts --no-audit --no-fund
COPY app/ ./
RUN npm run build && chown -R node .next
USER node
CMD ["npm", "start"]
