#!/usr/bin/env python3
"""Create a reproducible resolver corpus with packages, exports, tsconfig paths, and pnpm-style links."""

from __future__ import annotations

import os
import shutil
from pathlib import Path

ROOT = Path("/tmp/oxc-resolver-blood-corpus")


def write(path: Path, text: str) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text)


def main() -> None:
    if ROOT.exists():
        shutil.rmtree(ROOT)
    ROOT.mkdir(parents=True)

    app = ROOT / "app"
    write(app / "package.json", '{"name":"app","imports":{"#internal":"./src/hidden.ts","#feat/*":"./src/features/*.ts"}}\n')
    write(
        app / "tsconfig.json",
        """{
  // JSONC comments are stripped by both harnesses' loaders where needed.
  "compilerOptions": {
    "baseUrl": ".",
    "paths": {
      "@lib/*": ["src/lib/*"],
      "@app": ["src/index.ts"]
    }
  }
}
""",
    )
    write(app / "src" / "index.ts", "export const app = 1\n")
    write(app / "src" / "util.ts", "export const util = 1\n")
    write(app / "src" / "hidden.ts", "export const hidden = 1\n")
    write(app / "src" / "features" / "alpha.ts", "export const alpha = 1\n")
    write(app / "src" / "lib" / "math.ts", "export const math = 1\n")
    write(app / "src" / "nested" / "index.tsx", "export const nested = 1\n")
    write(app / "src" / "data.json", '{"ok":true}\n')
    write(app / "src" / "esm.mjs", "export default 1\n")
    write(app / "src" / "cjs.cjs", "module.exports = 1\n")

    # Bare package with main/module
    foo = app / "node_modules" / "foo"
    write(foo / "package.json", '{"name":"foo","main":"lib/index.js","module":"lib/index.mjs"}\n')
    write(foo / "lib" / "index.js", "module.exports = 1\n")
    write(foo / "lib" / "index.mjs", "export default 1\n")
    write(foo / "lib" / "extra.js", "module.exports = 2\n")

    # Conditional exports
    exp = app / "node_modules" / "exp"
    write(
        exp / "package.json",
        '{"name":"exp","exports":{".":{"import":"./esm.js","require":"./cjs.cjs","default":"./def.js"},"./feat/*":"./feat/*.js"}}\n',
    )
    write(exp / "esm.js", "export default 1\n")
    write(exp / "cjs.cjs", "module.exports = 1\n")
    write(exp / "def.js", "module.exports = 2\n")
    write(exp / "feat" / "one.js", "export default 1\n")

    # Scoped package
    scoped = app / "node_modules" / "@scope" / "pkg"
    write(scoped / "package.json", '{"name":"@scope/pkg","exports":{".":"./index.js","./sub":"./sub.js"}}\n')
    write(scoped / "index.js", "export default 1\n")
    write(scoped / "sub.js", "export default 2\n")

    # Nested node_modules
    nested = app / "src" / "deep" / "node_modules" / "local"
    write(nested / "package.json", '{"name":"local","main":"index.js"}\n')
    write(nested / "index.js", "module.exports = 1\n")
    write(app / "src" / "deep" / "file.ts", "export const deep = 1\n")

    # pnpm-style store + symlink
    store = app / "node_modules" / ".pnpm" / "bar@1.0.0" / "node_modules" / "bar"
    write(store / "package.json", '{"name":"bar","main":"index.js"}\n')
    write(store / "index.js", "module.exports = 1\n")
    link = app / "node_modules" / "bar"
    if link.exists() or link.is_symlink():
        link.unlink()
    os.symlink(os.path.relpath(store, link.parent), link)

    # Directory package without package.json uses index
    idx = app / "node_modules" / "onlyindex"
    write(idx / "index.js", "module.exports = 1\n")

    print(f"wrote {ROOT}")


if __name__ == "__main__":
    main()
