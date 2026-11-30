# Observations `topospec-observations/0.1`

What `topospec discover` writes: observations of the realization of a topology, each read by
one collector at one immutable revision (design § 10.2, § 10.3). The record follows the
`Observation` entity of `spec/5-evidence/observation.yaml`; `topospec_core::observe` reads and
writes it, and adapters in `crates/topospec-adapters` produce it. Version 0.1 of the file does
not yet carry the entity's `confidence`, `attribution` and `artifact_digest` (§ 22 R14): no
reader of this file uses them yet, and the GitHub adapter's observations are all exact reads of
one repository each.

## Shape

```json
{
  "schema": "topospec-observations/0.1",
  "observations": [
    {
      "id": "github:b10x:ess/repository",
      "subject": {"kind": "system", "id": "b10x:ess"},
      "assertion": {
        "type": "repository",
        "binding": "b10x:ess/repository",
        "locator": "https://github.com/beyond10x/ess",
        "repository": "beyond10x/ess",
        "visibility": "public",
        "archived": false,
        "default_branch": "main"
      },
      "source": "https://github.com/beyond10x/ess",
      "revision": "<40-hex commit>",
      "collector": "topospec-github@0.1.0",
      "observed_at": "2026-11-30T12:00:00Z"
    }
  ]
}
```

- `id`: the observation's ID, `<adapter>:<binding ID>`; the ID grammar of `docs/format.md`.
  Unique in the file; observations are sorted by it.
- `subject`: the entity observed, an endpoint reference (§ 22 R10 item 1).
- `assertion`: what is asserted, typed by `type` (§ 22 R10 item 7). Version 0.1 has one type:
  - `repository`: the repository binding `binding`, declared with `locator`, exists on its host
    as `repository` (`<owner>/<name>` as the host names it now), with that `visibility`
    (`public`, `private`, `internal`), archive state and default branch. A `repository` that
    differs from the locator's owner and name, beyond letter case and a `.git` suffix, means the
    repository was renamed or transferred.
- `source`: where the evidence was read; for a repository, its URL as the host gives it.
- `revision`: the immutable revision the evidence was read at, 40 lowercase hex digits. For a
  `repository` assertion it is the head commit of the default branch.
- `collector`: `<name>@<version>` of the adapter.
- `observed_at`: when the adapter read the evidence, UTC, `YYYY-MM-DDTHH:MM:SSZ`.

The file is written two-space indented with keys in the order above and a final newline. A
reader refuses an unknown key, a schema other than `topospec-observations/0.1`, a value outside
a closed set, a malformed ID, revision, collector or time, two observations with one ID, and a
file over 16 MiB.

## `topospec discover --adapter github`

```console
topospec discover --adapter github --spec <file> --output <file> [--replay <dir> | --record <dir>]
                  [--api <url>] [--timeout <seconds>]
```

For each repository binding of the spec whose locator is `https://github.com/<owner>/<name>`
(a final `/` or `.git` allowed), one observation. A repository binding with any other locator is
skipped and named on stderr. Requests are read-only GETs to the GitHub REST API, sent without a
credential: the adapter reads no token, so public repositories only (§ 22 R2), within the
anonymous rate limit.

1. Per owner, its repository listing `/users/<owner>/repos?per_page=100`, page by page along the
   `Link` header's `rel="next"`, at most 100 pages.
2. For a binding the listing does not hold, `/repos/<owner>/<name>`, following up to 3 redirects
   on `api.github.com`. GitHub answers a renamed or transferred repository's old name that way;
   the observation then carries the new name in `repository` and `source`.
3. Per binding, the default branch's head commit, `/repos/<owner>/<name>/commits/<branch>` with
   `Accept: application/vnd.github.sha`.

Every live request is bounded, so a run cannot hang on a stalled server: connecting, the TLS
handshake included, within 10 s, and the whole request, from its start to the last byte of its
body, within 30 s. `--timeout <seconds>` (1 to 300) replaces the 30 s; connecting is then
bounded by 10 s or that value, whichever is shorter. The recorded run over the six bindings of
`fixtures/b10x/` made 7 requests.

`--api <url>` replaces the API's base URL `https://api.github.com` with another `https://` URL
(a proxy, or a test server: the stalled-server test runs against one on the loopback
interface). Locators still name `https://github.com/`; links and redirects must stay on that
base URL.

Exit codes (design § 12.2): 0 the output is written; 2 invalid arguments, spec or recording;
4 the adapter failed or the output could not be written. The adapter fails, naming itself
(`topospec discover: github: …`), on a rate-limit response (403 with no requests remaining or a
`Retry-After`, or 429; the message gives the reset time when the API sends one), on any other
status it does not expect, on a repository the API does not show (404), on a body it cannot
read, on a request over its timeout (`no response from <url>: timeout: …`), and on a link or
redirect off the API's base URL. A failed run writes no output.

### Recordings

`--record <dir>` writes every response of a live run to `<dir>`: `responses.json` and one file
per body, numbered in request order. `--replay <dir>` answers each request from such a
recording and fails on a URL it has no response for; it makes no network request, and the
observations carry the recording's `recorded_at` as `observed_at`, so a replay reproduces its
run byte for byte.

```json
{
  "recorded_at": "2026-11-30T12:00:00Z",
  "responses": [
    {"url": "https://api.github.com/users/<owner>/repos?per_page=100", "status": 200,
     "headers": {"link": "…"}, "body": "01.json"}
  ]
}
```

A recording keeps the response status, the body and these headers only: `link`, `location`,
`retry-after`, `x-ratelimit-limit`, `x-ratelimit-remaining`, `x-ratelimit-reset`. Of a body
that is a repository or a listing of them it keeps the fields the adapter reads, `full_name`,
`html_url`, `visibility`, `archived` and `default_branch`; any other body is kept whole. It
keeps nothing of the request.

## Fixtures

- `fixtures/b10x/observations/github.json`: the observations of the six repository bindings of
  `fixtures/b10x/`, written by one live run, unauthenticated, outside the tests:

  ```console
  topospec discover --adapter github --spec fixtures/b10x/ecosystem.yaml \
    --record fixtures/adapters/github/b10x --output fixtures/b10x/observations/github.json
  ```

  The test step replays that recording and compares the result with the committed file byte for
  byte. Each revision was the head of the repository's default branch at `observed_at`.
- `fixtures/adapters/github/paginated/`, `rate-limited/`, `renamed/`: hand-written recordings
  with invented names (`example-org`), each beside the spec it is replayed for.
- No body under `fixtures/adapters/github/` is over 16 KiB, and the live recording holds only
  the fields the adapter reads (`topospec-adapters` test
  `github::the_recorded_fixtures_are_small_and_the_live_one_is_trimmed`).
