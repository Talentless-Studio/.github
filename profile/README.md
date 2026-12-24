![Talentless Studio](https://raw.githubusercontent.com/Talentless-Studio/.github/main/profile/skyline.png)

We build games in Kazakhstan and open-source the tools we use to review decisions and test translations.

## [Talentless Council](https://github.com/talentlesssghoul/talentless-council)

**Does a command-line tool need a desktop app?** Three reviewers disagree. Pick the argument you trust, follow it back to the original proposal, then reveal the authors. Did the final decision address your biggest concern?

[Download the offline demo](https://github.com/talentlesssghoul/talentless-council/releases/download/v0.1.0/index.html) · [Run a blind review with your own model CLIs](https://github.com/talentlesssghoul/talentless-council#connect-your-own-programs)

The demo is a single HTML file with scripted replies. Open it in a browser. No account or API key needed.

## [locqa](https://github.com/talentlesssghoul/locqa)

**Why does the game call every player “name”?** Flutter can build a translation with a missing placeholder. locqa checks ARB files before release, with extra rules for Kazakh.

| ARB string | Аян sees |
| --- | --- |
| `Сәлем, name!` | Сәлем, name! |
| `Сәлем, {name}!` | Сәлем, Аян! |

[Try the two-string example](https://github.com/talentlesssghoul/talentlesssghoul/blob/main/locqa-demo.md) · [Add the GitHub Action](https://github.com/talentlesssghoul/locqa/blob/main/examples/github-workflow.yml)

---

Did a review [miss an objection](https://github.com/talentlesssghoul/talentless-council/issues) or a translation [slip through CI](https://github.com/talentlesssghoul/locqa/issues)? Share a small, invented example and what you expected.

[Work with Talentless Studio](https://talentless.studio/)
