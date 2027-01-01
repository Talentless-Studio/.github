![Talentless Studio](https://raw.githubusercontent.com/Talentless-Studio/.github/main/profile/skyline.png)

Talentless Studio is a software studio in Almaty, Kazakhstan. We build apps, websites, CRM and games to order, and we make products of our own: the dating app [Iznanka](https://iznanka.me/), [12 browser games](https://talentless.studio/en/games/) on Playgama and the talentless channel ([@talentlesssghoul](https://talentless.studio/en/talentlesssghoul/)).

Our open-source projects cover Kazakh language technology, UI automation, audio and localization. [About the studio](https://talentless.studio/en/) · [All projects](https://talentless.studio/en/open-source/) · [Research notes](https://talentless.studio/en/research/)

## [Kazakh LLM Lab](https://github.com/talentlesssghoul/kazakh-llm-lab)

How many Kazakh passages fit in 128 tokens? Out of 488, **52** fit with Qwen3.5-4B and **353** with ISSAI’s optimized tokenizer. [Download the offline comparison](https://github.com/talentlesssghoul/kazakh-llm-lab/releases/latest/download/compare.html) to change the budget or choose another tokenizer. [Қазақша](https://github.com/talentlesssghoul/kazakh-llm-lab/blob/main/README.kk.md) · [English](https://github.com/talentlesssghoul/kazakh-llm-lab) · [Русский](https://github.com/talentlesssghoul/kazakh-llm-lab/blob/main/README.ru.md)

The [reading experiment](https://github.com/talentlesssghoul/kazakh-llm-lab/blob/main/METHODS.md#reading-and-instruction-language) uses 300 Kazakh questions. Change only the instruction language and see which answers improved and which got worse.

## [Vetka](https://github.com/Talentless-Studio/vetka)

**Can you still reach the lighthouse after a price change?** The ticket now costs two coins. Your old save puts you on the island with one coin. The only job is back on the pier.

[Load the stranded save](https://talentless-studio.github.io/vetka/?lang=en#beacon) or [compare all 10 saves](https://talentless-studio.github.io/vetka/?lang=en#lab) in your browser. Tick **Apply migration**. Lost goals drop from 2 to 0, but two routes still take longer.

## Engineering notes

- [Strings against numbers in Node and Rust, and SQLite 3.54 planning cached queries again](https://github.com/Talentless-Studio/.github/tree/main/engineering/rust-node) · Two benchmarks to run on your machine · [Article in Russian](https://talentless.studio/research/rust-ili-node/)
- [One 10-second scene, seven render stacks on a Mac](https://github.com/Talentless-Studio/.github/tree/main/engineering/mac-render) · Scene spec, every run and an encoder-only check · [Article in Russian](https://talentless.studio/research/dvizhki-video/)
- [One Letter Changes the Route. One Colon Changes the Ranking.](https://talentless.studio/en/research/kazakh-direction/) · Kazakh retrieval study · [Demo](https://huggingface.co/spaces/talentlesssghoul/kazakh-direction) · [Code and data](https://github.com/talentlesssghoul/kazakh-direction) · [Қазақша](https://talentless.studio/kk/research/kazakh-direction/) · [Русский](https://talentless.studio/research/kazakh-direction/)
- [When should a language model read the whole passage?](https://github.com/Talentless-Studio/.github/blob/main/engineering/glimmer-03.md) · Check 360 paired answers with a short Python script.
- [Why a second render hid a limiter bug](https://github.com/Talentless-Studio/.github/blob/main/engineering/vst3-mode.md)
- [Сколько места занимает казахский текст в окне языковой модели](https://github.com/Talentless-Studio/.github/blob/main/engineering/kk-01.md) · 488 parallel passages and a [90-question dataset](https://github.com/Talentless-Studio/.github/blob/main/engineering/kk-01.csv) (RU, [English](https://talentless.studio/en/research/kazakh-tokens/)).
- [Почему у кассеты в Изнанке пустует сторона Б](https://github.com/Talentless-Studio/.github/blob/main/engineering/iznanka-tape.md) · How two listeners share a playback position (RU, 18+).
- [When a browser agent sees the same button on a different record](https://dev.to/talentlessstudio/when-a-browser-agent-sees-the-same-button-on-a-different-record-34j1) · Reproduce a stale target in six lines of JavaScript or less.
- [One limiter, five ways to split a buffer](https://github.com/Talentless-Studio/.github/blob/main/engineering/audio.md) · Check whether an audio processor behaves differently at a block boundary.

## [Almaty 3D](https://github.com/Talentless-Studio/almaty-3d)

[Explore Almaty at night](https://almaty.talentless.studio/) or search for a street by its former name. The browser renders the buildings, streets and mountains from OpenStreetMap data. [Қазақша](https://github.com/Talentless-Studio/almaty-3d/blob/main/README.kk.md)

## [Astana 3D](https://github.com/Talentless-Studio/astana-3d)

[Walk around Astana in winter](https://astana.talentless.studio/): 50,464 buildings, a guided walk and a blizzard you can switch on. It runs on the engine of Almaty 3D. [Қазақша](https://github.com/Talentless-Studio/astana-3d/blob/main/README.kk.md)

## UI automation

**[Talentless Control](https://github.com/Talentless-Studio/talentless-control)** · Three buttons changed on a screen of thirty. [Run a Python example](https://github.com/Talentless-Studio/talentless-control/blob/main/demo.py) to see the three lines our Freefall fork sends about them. No screen permissions required.

**[Talentless Browser](https://github.com/Talentless-Studio/talentless-browser)** · [Open the offline inbox](https://github.com/Talentless-Studio/talentless-browser/releases/download/v0.1.0/demo.html), fix a fictional bug and compare the before and after snapshots. This release contains the DOM reader and demo.

## Audio and subtitles

**[Cue Gap](https://github.com/Talentless-Studio/cue-gap)** · Three source cues and two translated cues. The first two were merged. The last 1.2 seconds went missing. Check the SRT files offline with Python.

**[Pult](https://github.com/Talentless-Studio/pult)** · Write a processing chain as a command. Explore 19 Rust audio modules, run the mixer or [test a limiter](https://github.com/Talentless-Studio/pult/blob/main/modules/limiter/tests/standard.rs) without opening a DAW.

**[NIH-plug patches](https://github.com/Talentless-Studio/nih-plug)** · Inspect downstream changes for plugin developers, including how a live process call can tell when a host switches to offline rendering. [Changes and credits](https://github.com/Talentless-Studio/nih-plug/blob/main/CREDITS.md).

## Review and localization

### [Talentless Council](https://github.com/talentlesssghoul/talentless-council)

**Does a command-line tool need a desktop app?** Three reviewers disagree. Pick the argument you trust, follow it back to the original proposal, then reveal the authors. Did the final decision address your biggest concern?

[Download the offline demo](https://github.com/talentlesssghoul/talentless-council/releases/download/v0.1.0/index.html) · [Run a blind review with your own model CLIs](https://github.com/talentlesssghoul/talentless-council#connect-your-own-programs)

The demo is a single HTML file with scripted replies. Open it in a browser. No account or API key needed.

### [locqa](https://github.com/talentlesssghoul/locqa)

**Why does the game call every player “name”?** Flutter can build a translation with a missing placeholder. locqa checks ARB files before release, with extra rules for Kazakh.

| ARB string | Аян sees |
| --- | --- |
| `Сәлем, name!` | Сәлем, name! |
| `Сәлем, {name}!` | Сәлем, Аян! |

[Try the two-string example](https://github.com/talentlesssghoul/talentlesssghoul/blob/main/locqa-demo.md) · [Add the GitHub Action](https://github.com/talentlesssghoul/locqa/blob/main/examples/github-workflow.yml)

---

Did a review [miss an objection](https://github.com/talentlesssghoul/talentless-council/issues) or a translation [slip through CI](https://github.com/talentlesssghoul/locqa/issues)? Share a small, invented example and what you expected.

[Work with Talentless Studio](https://talentless.studio/)
