# tgapis/x

Scrapes Telegram API schemas every 5 hours via GitHub Actions and generates docs for a few libraries. Everything generated lands on the `data` branch, so `main` stays clean with just the scripts.

Live at: https://tgapis.github.io/x/

## What's on the data branch

Raw TL schemas and parsed JSON for tDesktop, TDLib, core, corefork, and blogfork. `botapi.json` covers the Bot API. There's also a layer-by-layer TL diff viewer for both tDesktop and TDLib, Telethon HTML docs built from the tDesktop schema, and raw API references for ferogram (Rust) and ferogram-py.

## How it works

`deploy.sh` is the main entry point that CI runs. It calls `scrape.py` to pull the Bot API docs, `schema.py` to grab TL schemas from telegram.org, and `get-all-tl.py` to build the diff viewer. Parsing `.tl` files into JSON is handled by `bin.js` and `index.js`. The ferogram and ferogram-py raw API docs are built by `rawdocs/build.sh`.

When the `data` branch changes, a dispatch is sent to `tgapis/pipeline` and `ankit-chaubey/ferobot` to kick off any downstream builds.

## Raw API docs from a schema

Needs git, Python 3.10+ and a Rust toolchain that supports edition 2024.

```bash
# the schema each library ships with
rawdocs/build.sh site

# any other schema
curl -fsSL https://raw.githubusercontent.com/tgapis/x/data/tdesktop.tl -o tdesktop.tl
rawdocs/build.sh site tdesktop.tl

# also check every example against the libraries
VERIFY=1 rawdocs/build.sh site
```

It clones both libraries from `main`, runs their own code generators, and writes `site/ferogram` and `site/ferogram-py`. Python names come from `tools/codegen.py` in ferogram-py. Rust names and field types are read from the files `ferogram-tl-types` generates.

Definitions without a page (generic wrappers such as `invokeWithLayer`) are listed on that site's index page.

The page layout, stylesheets and search script come from [Telethon](https://github.com/LonamiWebs/Telethon) (MIT).

## Lineage

This is part of a longer line of projects doing the same thing. Worth checking out [TelegramPlayground/TG-APIs](https://github.com/TelegramPlayground/TG-APIs) and [PaulSonOfLars/telegram-bot-api-spec](https://github.com/PaulSonOfLars/telegram-bot-api-spec) if you're into this space.

---

Developed by [Ankit Chaubey](https://github.com/ankit-chaubey).
