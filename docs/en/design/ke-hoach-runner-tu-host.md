---
style: ste80
lang: en
---

# Plan: Self-hosted GitHub Actions runner

Status: retired since 2026-11-19. The repo became public, so all jobs run on `ubuntu-latest` again (free for public repos). The workflow changed in PR `chore/runner-tu-host`. The first run passed all four jobs. The runner uses Docker Engine in Ubuntu, not Docker Desktop. Ubuntu does not inherit the Windows PATH (`/etc/wsl.conf`). Step 8 is unverified.

Status (03/12/2026): retired. CI runs on `ubuntu-latest`. The project owner removed the `monsport-wsl` runner and disabled the `WSL-KeepAlive` task. This file now serves only as a guide to rebuild a self-hosted runner if the repo returns to private. The sections "Agent tasks after the runner is Idle" and "Risks" do not apply right now.

Source: user, 2026-11-06. GitHub documentation: [Adding self-hosted runners](https://docs.github.com/en/actions/hosting-your-own-runners/managing-self-hosted-runners/adding-self-hosted-runners) and [configuring the self-hosted runner application as a service](https://docs.github.com/en/actions/hosting-your-own-runners/managing-self-hosted-runners/configuring-the-self-hosted-runner-application-as-a-service).

## Goal

CI uses zero GitHub Actions minutes. On 2026-11-06, the repo had used $6.18 of the $12 compute included in the plan. The billable cost is still $0. Half of the quota was used in 5 days, so this month could exceed the limit.

## Decisions made

| Item | Decision |
|---|---|
| Repo | On 2026-11-06, `Tlerd/MON-Sport` is PRIVATE. Check again before setup. A self-hosted runner is safe for a private repo. Never use it with a public repo |
| Runner OS | Linux x64. The `check` job uses `services: postgres:18`. The `image` job uses `docker build` and `docker run --network host`. Both need Docker on Linux |
| Preferred setup | An Ubuntu distro in WSL2 with Docker Engine installed in Ubuntu. Do not use Docker Desktop: its `--network host` does not expose ports to Ubuntu, and port 5432 on Windows is occupied |
| Alternative setup | Runner in a Docker container, mounting `/var/run/docker.sock`. Prone to network errors with `services` and `--network host`. Try only if the user wants it. If network errors occur, fall back to the preferred setup |
| Label | `monsport-local` |
| Jobs moved to new runner | `changes`, `check`, `image`, `gates` |
| Job kept on `ubuntu-latest` | `deploy` (keeps GCP secrets) |

## User tasks on the machine (done on 2026-11-07, except step 8 unverified)

1. Install Ubuntu in WSL2: `wsl --install -d Ubuntu` (PowerShell, Admin privileges). Restart the machine if prompted.
2. Turn off the `Ubuntu` toggle in Docker Desktop, Settings, Resources, WSL integration. Install Docker Engine in Ubuntu: download `https://get.docker.com` as `get-docker.sh`, then run `sudo sh get-docker.sh`. Run `sudo usermod -aG docker <user>`. Disable Windows PATH: add `[interop]` and `appendWindowsPath=false` to `/etc/wsl.conf`. Install Node for `pnpm/action-setup` with `sudo apt install -y nodejs npm`. Run `wsl --shutdown`. Verify in Ubuntu: `docker run --rm hello-world` and `which npm` (must output `/usr/bin/npm`).
3. Go to Settings, Actions, Runners, "New self-hosted runner", select Linux x64. Run the download and extraction commands on that page in Ubuntu.
4. Register: `./config.sh --url https://github.com/Tlerd/MON-Sport --token <TOKEN> --labels monsport-local --name monsport-wsl`. The token expires after 1 hour. Do not paste the token into chat or a file.
5. Test run: `./run.sh`. The terminal prints "Connected to GitHub" and "Listening for Jobs".
6. Install the service: `sudo ./svc.sh install`, `sudo ./svc.sh start`, `sudo ./svc.sh status`.
7. Install Google Chrome in Ubuntu (the `image` job needs it) and check `curl` and `git`: `sudo apt update && sudo apt install -y curl git`, then download and install the Google Chrome `.deb` package.
8. Keep WSL alive: the Task Scheduler task `WSL-KeepAlive` ("At log on") runs `wsl -d Ubuntu --exec sleep infinity`. Docker Engine and the runner service start automatically via systemd. Without this task, WSL shuts down Ubuntu when no window is open, and running jobs get canceled (happened on 2026-11-07). Run the task now with `schtasks /run /tn "WSL-KeepAlive"` in PowerShell. Testing after a machine reboot is not done yet. Windows must not sleep.

## Agent tasks after the runner is Idle

1. Change `runs-on` for `changes`, `check`, `image` in `.github/workflows/ci.yml` and for `gates` in `.github/workflows/pr-gates.yml` to `[self-hosted, monsport-local]`. Do not change `deploy.yml`.
2. In the same PR, add `docker rm --force monsport-ci-app || true` before the image startup step, and an `if: always()` cleanup step after the `verify-flow` step. The cleanup step also runs `docker image prune`. A self-hosted runner keeps the container and port 8080 when a run is canceled. The Postgres port for `services` is 55442, because Windows uses 5432.
3. Run a small PR to test. Read the logs: `services` and `--network host` work properly, and `image` finds Chrome.
4. A `chore/` PR has a Reviewer. Do not weaken `pnpm check`, CI, or hooks.

## Risks

| Risk | Mitigation |
|---|---|
| Machine shuts down or sleeps: CI hangs, `scripts/merge.mjs` waits forever | Keep the machine on. If needed, switch `runs-on` back to `ubuntu-latest` via a small PR |
| PR code runs on a personal machine | Private repo, only agents and the project owner open PRs. Do not enable fork PRs |
| Cloud Run permissions on a personal machine | Keep `deploy` on `ubuntu-latest`. This job uses an OIDC token and `gcloud` permissions (Workload Identity Federation). Do not put them on the self-hosted runner |
| The `image` job needs Google Chrome (`VERIFY_BROWSER: chrome`). Fresh Ubuntu in WSL has no Chrome | Add a user step: install Google Chrome (`.deb`) in Ubuntu, and check `curl` and `git` |
| Container `monsport-ci-app` and port 8080 remain after a canceled run. Old images take disk space | Agent task step 2: `docker rm --force monsport-ci-app \|\| true`, `if: always()` cleanup step, and `docker image prune` |
| WSL shuts down Ubuntu mid-job (runner "received a shutdown signal") | `WSL-KeepAlive` task (user step 8). Rerun canceled jobs with `gh run rerun <id> --failed` |
| Many minutes used before setup | Reduce minutes first: squash commits before push, skip `image` when only editing tests. Set a $0 budget in "Manage budgets" |

## Open items

| Question | Owner | Blocks |
|---|---|---|
| Machine reboot: is the runner `online` before Ubuntu is opened | Project owner | Step 8 |
