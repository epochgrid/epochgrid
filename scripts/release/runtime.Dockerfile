# Only the dependency stage has package management. The context contains
# the already verified Linux payload, never a source checkout or toolchain.
FROM ubuntu:24.04@sha256:168a88cc61bdd95c8f871e3903d4e0a525e340c2b28a70dadd6d1503ecc7c391 AS dependencies
RUN set -eu; \
    apt-get update; \
    apt-get install -y --no-install-recommends ca-certificates libc6 libgcc-s1; \
    mkdir -p /runtime/lib64 /runtime/lib/x86_64-linux-gnu /runtime/etc/ssl/certs /runtime/usr/share/epochgrid; \
    cp -L /lib64/ld-linux-x86-64.so.2 /runtime/lib64/; \
    for lib in libc.so.6 libm.so.6 libgcc_s.so.1; do \
        cp -L "/lib/x86_64-linux-gnu/$lib" /runtime/lib/x86_64-linux-gnu/; \
    done; \
    cp /etc/ssl/certs/ca-certificates.crt /runtime/etc/ssl/certs/; \
    for pkg in ca-certificates libc6 libgcc-s1; do \
        mkdir -p "/runtime/usr/share/doc/$pkg"; \
        cp -L "/usr/share/doc/$pkg/copyright" "/runtime/usr/share/doc/$pkg/"; \
        dpkg-query -W -f='${Package}=${Version}\n' "$pkg" >> /runtime/usr/share/epochgrid/os-packages.txt; \
    done

FROM scratch
COPY --from=dependencies /runtime/ /
COPY bin/ /usr/local/bin/
COPY BUILD.json LICENSE THIRD_PARTY_NOTICES README.md /usr/share/epochgrid/
ENV EPOCHGRID_PROFILE=production
ENV HOME=/state
USER 65532:65532
WORKDIR /state
STOPSIGNAL SIGINT
ENTRYPOINT ["/usr/local/bin/epochgrid-service"]
CMD ["--help"]
