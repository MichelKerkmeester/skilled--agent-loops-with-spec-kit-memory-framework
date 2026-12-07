# Channel setup assets

---

## 1. OVERVIEW

These files are what `bots channel setup <channel>` prints and uses. The step sheets are the text it prints for the steps no program can do. The Slack manifest is what its create link carries.

---

## 2. FILES

| File | What it holds |
|---|---|
| `slack-app-manifest.yaml` | Socket Mode on, the Messages tab on, interactivity on, bot scopes `chat:write` and `im:history`, bot event `message.im` |
| `telegram.md` | The manual steps, what setup does, the vault names and how remove undoes it for Telegram |
| `slack.md` | The manual steps, what setup does, the vault names and how remove undoes it for Slack |
| `signal.md` | The manual steps, what setup does, the vault names and how remove undoes it for Signal |
| `whatsapp.md` | The manual steps, what setup does, the vault names and how remove undoes it for WhatsApp |

---

## 3. KEEPING THEM TRUE

A sheet's "## Manual steps" section is printed line by line as written, except that setup takes the backticks off each inline code span, so an address wrapped in backticks for the markdown checks reads bare in the terminal. Edit it as the operator should read it. Setup finds that section by its heading, so the frontmatter block at the top of each sheet is never printed. A test pins the manifest scopes to the Slack methods the transport calls.
