#docker build -t otel-analytics:1.0 .
FROM node:26-alpine AS build

WORKDIR /usr/src/app

COPY package.json .
COPY package-lock.json .

RUN --mount=type=cache,target=/root/.npm npm ci

COPY src/index.ts src/index.ts
COPY tsconfig.json .

RUN npm run build

FROM node:26-alpine

WORKDIR /usr/src/app

COPY package.json .
COPY --from=build /usr/src/app/node_modules node_modules/
COPY --from=build /usr/src/app/dist/index.js dist/

CMD ["node", "dist/index.js"]
