# tgapis/x

Telegram API schemas, layer diffs and raw API docs, updated every 5 hours by GitHub Actions.

Docs are rebuilt every 5 hours. The ferogram and ferogram-py references follow the schema on each library's `main` branch, which may be behind tDesktop.

Website: https://tgapis.github.io/x/

## Schemas

The scripts are on `main`. Generated files are on the `data` branch.

| Schema | Source | Files |
| --- | --- | --- |
| tDesktop | [telegramdesktop/tdesktop](https://github.com/telegramdesktop/tdesktop) | `tdesktop.tl`, `tdesktop.json` |
| TDLib | [tdlib/td](https://github.com/tdlib/td) | `tdlib.tl`, `tdlib.json` |
| Core | core.telegram.org | `core.tl`, `core.json` |
| Corefork | corefork.telegram.org | `corefork.tl`, `corefork.json` |
| Blogfork | blogfork.telegram.org | `blogfork.tl`, `blogfork.json` |
| Bot API | core.telegram.org/bots/api | `botapi.json`, `botapi.min.json` |

The site also has layer diffs for tDesktop and TDLib, and raw API docs for ferogram, ferogram-py and Telethon.

## Build the ferogram docs locally

You need git, Python 3.10+ and a Rust toolchain with edition 2024 support.

```bash
rawdocs/build.sh site

# use a different schema
rawdocs/build.sh site path/to/schema.tl

# also check the examples against the libraries
VERIFY=1 rawdocs/build.sh site
```

Output goes to `site/ferogram` and `site/ferogram-py`.

## Credits

- Maintained by [Ankit Chaubey](https://github.com/ankit-chaubey)
- Docs layout, stylesheets and search from [Telethon](https://github.com/LonamiWebs/Telethon) (MIT)
- Related projects: [TG-APIs](https://github.com/TelegramPlayground/TG-APIs), [telegram-bot-api-spec](https://github.com/PaulSonOfLars/telegram-bot-api-spec)
