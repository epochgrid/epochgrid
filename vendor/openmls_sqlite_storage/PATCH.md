# OpenMLS SQLite storage compatibility

Source is the MIT-licensed openmls_sqlite_storage 0.3.0 crate from crates.io
(SHA256 e7a48acaffbed1bbed61c5030193e374ff4914331ed5f4a604bd5a4692c0a713).
The src, migrations, tests and README.md are unchanged. LICENSE comes from
OpenMLS commit 3a3e35de3feeca8f6605143c464d5452ae584d43.

The normalized Cargo.toml changes rusqlite from 0.37 to 0.43 and refinery from
0.9 to 0.10 so the workspace can use the newer bundled SQLCipher without changing the
OpenMLS traits or database migrations. Remove this patch when the stable provider
supports the upgraded bindings. Recheck the source hash and license on updates.
