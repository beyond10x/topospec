# Observations `topospec-observations/0.1`

What `topospec discover` writes: observations of the realization of a topology, each read by
one collector at one immutable revision (design § 10.2, § 10.3). The record follows the
`Observation` entity of `spec/5-evidence/observation.yaml`; `topospec_core::observe` reads and
writes it, and adapters in `crates/topospec-adapters` produce it. Every field the entity
requires is in the record, `confidence` and `attribution` included (§ 22 R14 (6), R22). The
entity's one optional field, `artifact_digest`, follows `attribution` where there is an artifact
and is absent where there is none: the GitHub adapter writes none, as a read of the API has no
artifact to hash; the Cargo adapter writes `git-blob:<blob hash>` of the manifest read
([`cargo-evidence.md`](cargo-evidence.md), R21). A reader refuses an empty one or one holding
white space. The schema stays `topospec-observations/0.1`, as nothing outside this
repository reads the file yet (R22).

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
      "observed_at": "2026-11-30T12:00:00Z",
      "confidence": "exact-api",
      "attribution": "exact"
    }
  ]
}
```

- `id`: the observation's ID, `<adapter>:<binding ID>`; the ID grammar of `docs/format.md`.
  Unique in the file; observations are sorted by it.
- `subject`: the entity observed, an endpoint reference (§ 22 R10 item 1).
- `assertion`: what is asserted, typed by `type` (§ 22 R10 item 7). Version 0.1 has three
  types: `build_depends_on` and `test_depends_on`, a dependency a manifest declares, are the
  Cargo adapter's ([`cargo-evidence.md`](cargo-evidence.md), which also gives their IDs), and:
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
- `confidence`: how sure the collector is of the assertion, text that is not empty (§ 10.3
  writes `exact-manifest` for a manifest read). The GitHub adapter writes `exact-api`: the API's
  own record of the repository.
- `attribution`: `exact` when the observation is attributable to its subject alone, `ambiguous`
  when it is not (§ 6.6). The GitHub adapter writes `ambiguous` for every binding of a repository
  that is bound to more than one system, one observation per binding; a system with two bindings
  to one repository is still `exact`. Two bindings name one repository when the API gives them
  one `<owner>/<name>`, so an old name that redirects counts with the new one. The ambiguity does
  not lower `confidence`: the facts are exact, only the system they belong to is not (R22).

The file is written two-space indented with keys in the order above and a final newline. A
reader refuses an unknown or a missing key, a schema other than `topospec-observations/0.1`, a
value outside a closed set, a malformed ID, revision, collector or time, an empty confidence,
two observations with one ID, and a file over 16 MiB.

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
   `Link` header's `rel="next"`, at most 100 pages. A 404 on the first page (an owner that was
   renamed, or that the API does not show) lists nothing, and step 2 looks up each of its
   bindings; a 404 on a later page fails the run.
2. For a binding the listing does not hold, `/repos/<owner>/<name>`, following up to 3 redirects
   on `api.github.com`. GitHub answers a renamed or transferred repository's old name, and a
   repository of a renamed owner, that way; the observation then carries the new location in
   `repository` and `source`.
3. Per binding, the default branch's head commit, `/repos/<owner>/<name>/commits/<branch>` with
   `Accept: application/vnd.github.sha`.

A URL is requested once per run, however many bindings need it, so a recording holds each URL
once and replays.

Every live request is bounded, so a run cannot hang on a stalled server: connecting, the TLS
handshake included, within 10 s, and the whole request, from its start to the last byte of its
body, within 30 s. `--timeout <seconds>` (1 to 300) replaces the 30 s; connecting is then
bounded by 10 s or that value, whichever is shorter. The recorded run over the six bindings of
`fixtures/b10x/` made 7 requests. The request bound is tested against a stalled server on the
loopback interface; the connect bound is tested only as its constant
(`http::the_live_transport_bounds_the_connection_and_the_request`), since a connection that
stalls before it is accepted needs a route off the loopback interface, which the test step does
not have.

`--api <url>` replaces the API's base URL `https://api.github.com` with another `https://` URL
(a proxy, or a test server: the stalled-server test runs against one on the loopback
interface). Locators still name `https://github.com/`; links and redirects must stay on that
base URL. A URL with a user or a password in it is refused with exit 2, and the message does
not repeat it: every adapter message and every recording names URLs built on the base URL.

Exit codes (design § 12.2): 0 the output is written; 2 invalid arguments, spec or recording;
4 the adapter failed or the output could not be written. A spec is invalid when it does not load
or resolve, and when a system is in a state its lifecycle does not hold or records an assessment
its ecosystem does not declare: those exit 2 with the lines `topospec validate` prints
(`TS-LIFECYCLE-STATE`, `TS-ASSESSMENT-NAME`, `TS-ASSESSMENT-READING`; [`format.md`](format.md)
"Declared lifecycle", design § 22 R30 (4)), before any recording or request. A recording is
invalid when its `responses.json` does not parse, has an unknown or a missing key or a value of
the wrong type, a `recorded_at` that is not a UTC time `YYYY-MM-DDTHH:MM:SSZ`, a body name that is not a plain
file name or a URL recorded twice; the message names the file and the JSON path
(`…/responses.json: $.recorded_at: …`). The adapter fails, naming itself
(`topospec discover: github: …`), on a rate-limit response (403 with no requests remaining or a
`Retry-After`, or 429; the message gives the reset time when the API sends one), on any other
status it does not expect, on a repository the API does not show (404), on a body it cannot
read, on a request over its timeout (`no response from <url>: timeout: …`), and on a link or
redirect off the API's base URL. A failed run writes no output. The output is written to a
temporary file beside it (`.<name>.<pid>.tmp`) and renamed into place, so a write that fails
leaves a previous file as it was.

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
  byte. Each revision was the head of the repository's default branch at `observed_at`. A change
  of the record is regenerated from the recording, without a request (`--replay
  fixtures/adapters/github/b10x` in place of `--record`); R22 added `confidence` and
  `attribution` that way.
- `fixtures/adapters/github/paginated/`, `rate-limited/`, `renamed/`: hand-written recordings
  with invented names (`example-org`), each beside the spec it is replayed for.
- No body under `fixtures/adapters/github/` is over 16 KiB, and the live recording holds only
  the fields the adapter reads (`topospec-adapters` test
  `github::the_recorded_fixtures_are_small_and_the_live_one_is_trimmed`).
