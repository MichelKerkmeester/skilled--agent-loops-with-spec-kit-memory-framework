---
title: "Custom pi Providers"
description: "Providers added to pi by config in .pi/models.json rather than shipped in pi's builtin catalog, with the llmgateway (DevPass) and OpenScale setup, key handling and removal."
trigger_phrases:
  - "custom pi providers"
  - "llmgateway pi config"
  - "pi models.json custom provider"
  - "add provider to pi by config"
  - "openscale pi config"
  - "openscale opencode credential import"
---

# Custom pi Providers

> Providers wired into pi by config in `.pi/models.json`, not shipped in pi's builtin catalog.

---

## 1. OVERVIEW

pi (`@earendil-works/pi-coding-agent`) builds its runtime provider set from its compiled-in catalog plus every `providers.*` block in `.pi/models.json`. It does not consult a models.dev-style registry, so a provider pi does not ship can still be added here with no code, extension or CLI change. Pi reads `models.json` and `settings.json` from its agent directory (`~/.pi/agent/` by default), not from the project. On a machine where those two files are symlinks to the main checkout's `.pi/` copies, an edit made in a worktree reaches pi only after it lands in the main checkout, or in a run whose `PI_CODING_AGENT_DIR` holds the worktree's copies.

This file documents each custom provider: what it is, why it is wired by config and how to operate or remove it.

---

## 2. LLMGATEWAY (DEVPASS)

Routes two models through the operator's **DevPass** subscription at LLM Gateway (`https://api.llmgateway.io/v1`, OpenAI-compatible), the same account and key opencode already uses. LLM Gateway is not a pi builtin, so without this block pi's picker and `--list-models` never show it. DevPass meters per token at normal API list rates; the plan's 3x credit bonus discounts the bill rather than removing it.

### Where It Lives

- Provider block: `.pi/models.json` under `providers["llmgateway"]`, with two models. The gateway fronts many more, and only these two are on the roster
- Enabled in the picker: `.pi/settings.json` `enabledModels`, entries `"llmgateway/deepseek-v4.1-flash-1017"` and `"llmgateway/glm-5.3-flash"`. The older `deepseek-v4.1-flash` is no longer registered here, so Pi cannot run it
- Default: `.pi/settings.json` sets no `defaultProvider` or `defaultModel`, and its global `defaultThinkingLevel` is `max`. This block's DeepSeek V4.1 Flash 1017 route is the deep-loop fan-out default. A direct cli-pi dispatch names its model, and its default is OpenScale (§6)

**Model ids are BARE, and the pi reference is two-segment**: `llmgateway/<id>`, e.g. `llmgateway/deepseek-v4.1-flash-1017`. A provider-prefixed id inside the block is the easy mistake: see the gotcha below.

### Dispatch

```bash
pi -p "…" --provider llmgateway --model llmgateway/deepseek-v4.1-flash-1017 --thinking max
```

Swap the id for `glm-5.3-flash`. Pi no longer carries the 2026-09-10 release; reproduce it through OpenCode. GPT-6 Luna is not on this route: Pi reaches it only through the `openai` provider.

### Thinking And Effort

Both are reasoning models, and their ladders differ, so each carries its own `thinkingLevelMap`:

| Model | Ceiling | Notes |
|-------|---------|-------|
| `deepseek-v4.1-flash-1017` | `max` | **The deep-loop fan-out default DeepSeek route**, the 2026-10-17 release. **Image-capable.** $0.15 in and $0.60 out per million tokens, cached reads $0.003, which keeps it under the gateway's Premium threshold. Three efforts plus off: `low`, `high` and `max`. On the gateway `minimal` folds into `low`, `medium` and `xhigh` fold into `high`, `none` disables thinking, and the default is `high`. In pi this block maps `xhigh` to `null`, so `--thinking xhigh` rounds up to `max`. `ultra` and the integer form are rejected here. It carries the `"compat": {"supportsDeveloperRole": false}` entry, because the developer-role rejection described in the gotcha applies to it |
| `glm-5.3-flash` | `max` | Full ladder. Note this route has BOTH `xhigh` and `max`, unlike GLM-5.3-Flash on OpenRouter or opencode-go, which top out at `max` with no `xhigh` |

The global `defaultThinkingLevel` is `xhigh`. The two models do not share one ladder: GLM-5.3-Flash has a real `xhigh` above `high`, and DeepSeek marks `xhigh` unsupported so Pi rounds it up to `max`. Pass `--thinking` explicitly rather than relying on a default that means different things per route.

No provider-level `compat.thinkingFormat` is set. The block spans several model families whose thinking formats differ, and a provider-wide hint would apply the wrong one to some of them; pi's default OpenAI-compatible parsing handles them, confirmed by real dispatches.

### The Gotcha: Bare Ids, Not Slashed

The LLM Gateway API takes the **bare** model id and rejects a provider-prefixed one. Confirmed against the live API: `"model": "deepseek-v4.1-flash"` returns `200`, while `"model": "llmgateway/deepseek-v4.1-flash"` returns `400`. The failure hides from `--list-models` and `pi auth check` and appears only on a real dispatch. `deepseek-v4.1-flash-1017` takes the same bare form: it is its own id, not a slashed variant of the older one.

The gateway rewrites the id upstream: a `deepseek-v4.1-flash` request comes back reporting `deepseek/deepseek-v4.1-flash`, GLM as `zai/glm-5.3-flash`. That upstream name is informational; never send it.

**The DeepSeek entry needs `"compat": {"supportsDeveloperRole": false}`.** Since 2026-09-18 the gateway serves `deepseek-v4.1-flash` from a `runware` upstream that answers `400 "The request was rejected"` to any request whose system prompt uses the `developer` role, and pi uses that role for every reasoning model. A raw request isolated it: the same body returns 200 with role `system` and 400 with role `developer`. `pi auth check` still reports ready, so the failure only shows at request time. GLM-5.3-Flash's upstream accepts `developer`, which is why only DeepSeek broke.

---

## 3. SUPPLYING THE API KEY

No secret is stored in this repo. The provider's `apiKey` is pi's `!command` form, `"!security find-generic-password -s llmgateway-api-key -w"`, so the key comes from the macOS Keychain. pi runs the command at request time and does not cache the result, so the key is read on each request and never sits in a process environment. Three ways to provide it, in the order to prefer:

1. **macOS Keychain (recommended)**: run this once and paste the key at the prompt.

   ```bash
   security add-generic-password -U -s llmgateway-api-key -w
   ```

   `-w` with no value makes `security` prompt for the key, so the key never appears in shell history or in a command's arguments. `-U` updates the item when it exists, so the same command rotates the key.
2. **Environment variable**: for a machine with no Keychain, set `apiKey` back to `"${LLMGATEWAY_API_KEY}"` and export the key in `~/.zshenv`, so non-interactive and dispatched shells inherit it too. The fan-out runner still passes `LLMGATEWAY_API_KEY` through to a `cli-pi` child for a machine on this setup.
3. **pi login**: run `pi /login <provider>` and paste the key into the api-key dialog. pi stores it in its own auth store (`~/.pi/agent/auth.json`), separate from opencode's. Note pi does **not** import opencode's key, even where both tools hold a credential for the same account.

**Why the Keychain beats an exported variable.** An exported key sits in the environment of every process the shell starts. On macOS `pgrep -fl`, `pkill -fl` and `ps eww` print that environment next to the command line, so a routine "is pi still running" check once put the key in a session transcript. A key that lives in the Keychain is in no process environment, so those listings have nothing to show. The repository also refuses those listings for an agent, as [the dispatch hooks README](../.skilled/hooks/cli-dispatch/README.md) says. That refusal is a second layer and not a reason to keep the key in the environment.

The stored credential wins over the config value, and it is the more fragile of the two: it lives under the resolved pi agent directory, so any session running with a different `PI_CODING_AGENT_DIR` or `HOME` cannot see it. The Keychain and environment routes are the portable ones. Treat `/login` as the interactive convenience.

Until a key is present the provider reports as unattached at stream time. It does not break pi startup, `/login` or the other models.

### The Placeholder Syntax Is pi's, Not Opencode's

pi resolves config values with `$ENV_VAR`, `${ENV_VAR}`, `!command`, `$$` and `$!`, documented under "config value syntax" in pi's own `docs/custom-provider.md`. It has **no** `{env:VAR}` form; that is opencode's syntax, and opencode's provider blocks are where it is easy to copy from.

Writing `{env:LLMGATEWAY_API_KEY}` does not fail loudly. pi accepts it as a **literal** API key and sends that exact string to the provider, which answers `401 Unauthorized` on the first real dispatch. A `/login`-stored credential masks the whole thing, so the provider looks healthy in an interactive session while every session with its own agent directory fails. An A/B test confirmed the behavior: with an identical isolated agent dir, an empty `auth.json` and the key exported, `{env:...}` returned the 401 and `${...}` returned a real model reply. The `!command` form was checked the same way with the Keychain command and no key variable in a clean environment, and pi answered normally.

pi keeps its own auth store. Opencode's existing credential (`~/.local/share/opencode/auth.json`) is not shared or auto-imported into pi. You give the key to pi once.

---

## 4. VERIFY

```bash
pi --list-models | grep llmgateway
# real round-trip (needs a key) proves each bare id is accepted:
pi -p "reply OK" --provider llmgateway --model llmgateway/deepseek-v4.1-flash-1017 --thinking max --mode text
pi -p "reply OK" --provider llmgateway --model llmgateway/glm-5.3-flash --thinking max --mode text
```

Expected: the list shows the two `llmgateway` rows, and each dispatch returns a model reply rather than a `400 Provider llmgateway does not support model …` or a `401 Unauthorized`. The older `deepseek-v4.1-flash` is no longer registered here, so pin it on OpenCode when a run must reproduce the 2026-09-10 release.

`pi auth check` is **not** a credential test here. It never sends a completion, so it reports `{"status":"ready"}` whenever the provider block carries any non-empty `apiKey` value, including an unresolved placeholder that the provider will reject. Only the round-trip lines prove the credential. Its one honest signal is the opposite direction: `{"status":"invalid","reason":"invalid_state"}` means the provider block itself did not load.

---

## 5. REMOVE

To drop llmgateway, delete the `providers["llmgateway"]` block from `.pi/models.json` and its two `"llmgateway/…"` lines from `.pi/settings.json` `enabledModels`. Take the bare `deepseek-v4.1-flash-1017` and `glm-5.3-flash` literals out of the fan-out roster and provider map, or those lineages fail.

To drop a single model, remove its object from the provider block and its `enabledModels` line. No other cleanup is needed. There is no builtin and no stored state beyond an optional pi-login credential you can clear separately.

---

## 6. OPENSCALE

Routes DeepSeek V4.1 Flash through the operator's **OpenScale Unlimited** plan at `https://api.openscale.so/v1`, OpenAI-compatible. The plan bills a flat monthly price with unlimited tokens on that one model. It is the default model for a direct cli-pi or cli-opencode dispatch. The deep-loop fan-out keeps DevPass as its default and reaches OpenScale only when a lineage names it.

Neither pi nor OpenCode ships OpenScale, so both get it by config.

### Where It Lives

- pi: `.pi/models.json` under `providers["openscale"]`, with one model, `deepseek/deepseek-v4.1-flash`. The block sets `"compat": {"sendSessionAffinityHeaders": true}` like the LLM Gateway block, so the cache optimizer does not flag it. A placeholder-key call with those headers still got OpenScale's own `401`, so its edge does not refuse them. The picker entry is `"openscale/deepseek/deepseek-v4.1-flash"` in `.pi/settings.json` `enabledModels`
- OpenCode: `opencode.json` under `providers.openscale`, in the OpenCode 2 `providers` schema (`package`, `settings.baseURL`, `compatibility.reasoningField`, `capabilities.reasoning.effort`). The repository's `model` and its `build` and `plan` agents select it
- Fan-out: the literal `openscale/deepseek/deepseek-v4.1-flash` in `PI_SUPPORTED_MODELS`, mapped to provider `openscale` with itself as the selector. An OpenCode lineage passes the same id to `-m`

**Model ids keep the vendor path, so the selector has three segments**: `openscale/deepseek/deepseek-v4.1-flash`. OpenScale's own id is `deepseek/deepseek-v4.1-flash`, and that is what goes on the wire. This is the opposite of the LLM Gateway rule in §2.

### Dispatch

```bash
pi -p "…" --model openscale/deepseek/deepseek-v4.1-flash --thinking max --mode text --offline </dev/null
opencode run --standalone -m openscale/deepseek/deepseek-v4.1-flash#max --format json "…" </dev/null
```

### Thinking And Effort

OpenScale accepts `low`, `high` and `max` plus `none`. It runs `minimal` as `low` and both `medium` and `xhigh` as `high`. The default is `high`. The pi block maps those three aliases to `null`, so pi rounds them up rather than sending a level that changes nothing. The Flash pin forces `max` in the fan-out. Reasoning arrives in `reasoning_content`, which is why the OpenCode block names that field.

### The Plan's Limits

- **One model.** A plan key (`sk-openscale-plan-…`) covers `deepseek/deepseek-v4.1-flash`. Any other OpenScale model, and any `:fast` id, answers `400 model_not_in_plan`. A pay-as-you-go key (`sk-openscale-…`) bills the account balance on every call instead, so store the plan key
- **Two at full speed.** The 2-agent plan runs two requests at once. A third waits for a free slot by default, with no error and no stated maximum wait. Extra slots run at lower priority and lower speed
- **Per-minute caps.** 100 requests and 10M tokens per minute per model, shared by every key on the account. Over either cap the API answers `429` with `Retry-After`
- **Personal use.** OpenScale's terms limit the plan to your own agents. Sharing the key or putting it behind an app breaks them

### Supplying The API Key

The key lives in the macOS Keychain as `openscale-api-key`. Store it once. The command prompts for the key, so it never appears in shell history or a command's arguments:

```bash
security add-generic-password -U -a "$USER" -s openscale-api-key -w
```

**pi** reads it with no further step. The block's `apiKey` is `"!security find-generic-password -s openscale-api-key -w"`, so pi runs that command at request time and the key never sits in a process environment.

**OpenCode** has no command form for a key, so import the Keychain value into OpenCode's own credential store once. The key travels through pipes only:

```bash
security find-generic-password -s openscale-api-key -w \
  | python3 -c 'import json,secrets,string,sys; a=string.ascii_letters+string.digits; print(json.dumps([{"id":"cred_"+"".join(secrets.choice(a) for _ in range(26)),"integrationID":"openscale","label":"OpenScale","active":True,"value":{"type":"key","key":sys.stdin.read().strip()}}]))' \
  | opencode auth import
```

`opencode auth list` then shows `OpenScale … stored`. To rotate the key, update the Keychain item with the same `add-generic-password -U` command, remove the old credential with `opencode auth logout`, and import again. The provider block also lists `OPENSCALE_API_KEY`, so an exported variable works for a direct dispatch on a machine with no Keychain, with the same exposure §3 describes for LLM Gateway. The deep-loop fan-out does not pass `OPENSCALE_API_KEY` through to a child, so a lineage that names OpenScale needs the Keychain item or the stored OpenCode credential.

### Verify

```bash
pi --list-models | grep openscale
opencode models --standalone | grep '^openscale/'
pi -p "Reply with the single word: ok" --model openscale/deepseek/deepseek-v4.1-flash --thinking max --mode text --offline </dev/null
opencode run --standalone -m openscale/deepseek/deepseek-v4.1-flash#max --format json "Reply with the single word: ok" </dev/null
```

The two listings prove the config loaded. They do not prove the key, because both list the model with no key at all. Only the two round-trips do. A `401 missing_api_key` means no key reached OpenScale, `401 invalid_api_key` means a wrong one did, and `400 model_not_in_plan` means a pay-as-you-go key or an id outside the plan.

### Remove

Delete `providers["openscale"]` from `.pi/models.json` and its `enabledModels` line from `.pi/settings.json`. Delete `providers.openscale` from `opencode.json` and point its `model` and agent models at another roster id first. Take `openscale/deepseek/deepseek-v4.1-flash` out of `PI_SUPPORTED_MODELS`, `PI_ALLOWED_MODELS`, `PI_MODEL_PROVIDERS` and `PI_MODEL_SELECTORS`. Then clear the credentials with `opencode auth logout` and `security delete-generic-password -s openscale-api-key`.
