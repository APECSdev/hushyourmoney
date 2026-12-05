FROM node:22-slim

RUN mkdir /usr/src/app
WORKDIR /usr/src/app
ENV PATH /usr/src/app/node_modules/.bin:$PATH

# pnpm via corepack (bundled with Node 22). The packageManager field in
# package.json pins the exact pnpm version; every install below is frozen
# to the committed pnpm-lock.yaml (migrated from yarn 2026-12-05 — the old
# yarn builds never copied a lockfile, so every image re-resolved fresh).
RUN corepack enable

COPY package.json pnpm-lock.yaml pnpm-workspace.yaml /usr/src/app/
RUN pnpm install --frozen-lockfile

COPY . /usr/src/app
RUN pnpm run build

EXPOSE 3000

CMD ["node", ".output/server/index.mjs"]
