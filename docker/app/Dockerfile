FROM node:24-bookworm-slim AS node

FROM rust:1.99-bookworm

ARG UID=1000
ARG GID=1000

COPY --from=node /usr/local/bin/node /usr/local/bin/node
COPY --from=node /usr/local/lib/node_modules /usr/local/lib/node_modules
RUN ln -s ../lib/node_modules/npm/bin/npm-cli.js /usr/local/bin/npm \
    && ln -s ../lib/node_modules/npm/bin/npx-cli.js /usr/local/bin/npx

RUN rustup component add rustfmt clippy

# WSL2 のバインドマウント上で生成物の所有者がホストユーザーと一致するよう、同じ UID/GID で動かす
# 名前付きボリュームのマウント先(registry / build)は、未作成だと root 所有でマウントされ書き込めないため先に作る
RUN groupadd -g ${GID} app && useradd -m -u ${UID} -g ${GID} -s /bin/bash app \
    && mkdir -p /app /usr/local/cargo/registry /usr/local/cargo/build \
    && chown -R app:app /app /usr/local/cargo
USER app

ENV LARAVEL_CLI_NO_MODIFY_PATH=1
RUN curl -fsSL https://laravel.com/install.sh | sh
ENV PATH=/home/app/.laravel/bin:${PATH}

WORKDIR /app
