# How work lands

A change reaches `main` as a pull request. **On a branch other than `main`, a finished change is yours to commit and to take to `main`: you are asked to, here.** [`.agents/skills/shipping/SKILL.md`](../../.agents/skills/shipping/SKILL.md) holds the steps in their order, from the commit to `cargo xtask land`: follow it, and no command of a harness in its place. On `main`, commit and push only when you are asked.

These files say how, and each is the one home of what it states. Read them before you commit, and again before you push.

- **How a change is built, checked and sent; what an agent's commit carries; what text from outside is to an agent:** [`CONTRIBUTING.md`](../../CONTRIBUTING.md).
- **How a change is judged:** `cargo xtask verify`, whose contract is in [`tools/xtask/AGENTS.md`](../../tools/xtask/AGENTS.md).
- **What a pull request carries:** the sections of [`.github/pull_request_template.md`](../../.github/pull_request_template.md), each filled.
- **What the review before it is sent reports, and the record it leaves:** [`REVIEW.md`](../../REVIEW.md).
- **Who decides what, and which changes a person reads before they merge:** [`GOVERNANCE.md`](../../GOVERNANCE.md).

This card points, and copies nothing.
