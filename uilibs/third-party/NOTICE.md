# INFINITE UI third-party notices

INFINITE UI is MIT-licensed. The following upstream open-source files are
included for provenance; they are not executed or bundled as React, Lit or Sass
dependencies. Modified, dependency-free implementations use INFINITE's own
light/dark tokens and interaction code.

## Material Web — Apache License 2.0

Copyright 2022 Google LLC. Source:
[Material Web elevation/internal/_elevation.scss](https://github.com/material-components/material-web/blob/main/elevation/internal/_elevation.scss)
(Git blob `020757a513bd94cb5557b2aa7ce7cd5cca019c37`).
Preserved source: `material-elevation.scss`. License: `material-web-LICENSE.txt`.
INFINITE's elevation CSS in `../infinite.css` ports the clamped level math
to plain CSS, drops Sass and shadow pseudo-elements, and adapts the shadows
to the existing INFINITE palette. FABs and elevated cards use it.

## ReUI — MIT

Copyright (c) 2025 Keenthemes Inc. Source:
[Keenthemes ReUI](https://github.com/keenthemes/reui/tree/34c839ca20c576c99b1eb16739509431f1e5e1aa/registry-reui/bases/radix/components).
License: `reui-LICENSE.md`. The preserved freely available component samples
are the outline button, success badge, single-item carousel, and discretely
stepped multi-thumb slider from the Radix registry. The INFINITE adaptations
use semantic vanilla HTML/CSS/JS, local slide content, native form controls,
and existing INFINITE color tokens. No Pro content, remotely loaded sample
images, React, Tailwind, or external CDN scripts are used.

The other component examples are INFINITE implementations, not upstream
framework replicas. The original upstream source files are available for
review; they are not standalone INFINITE programs.
