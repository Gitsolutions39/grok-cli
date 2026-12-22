<h1 align="center">Grok Cli - Terminal Prompt Client on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-44cc11?style=flat&labelColor=555" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3fb950?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-3178c6?style=flat&labelColor=555" alt="Release v1.0"></p>

<p align="center"><i>Grok Cli - CLI prompt tool, piped file input, Windows terminal AI</i></p>

<p align="center"><img src="./assets/cover.png" alt="Grok Cli on Windows, reference page banner" width="100%"></p>

<h2 align="center">🚀 One-Click Setup</h2>
​
<p align="center">
  <a href="https://gitsolutions39.github.io/grok-cli/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>
​
## The user

A DevOps engineer who has run Grok Cli on Windows for about a year, mostly for scripted prompts in release pipelines and quick file summaries during incident triage.

## Opening question

> Q: What does day to day use of Grok Cli actually look like for you?

Most mornings it is one-liners. I pipe a log file into Grok Cli with `type app.log | grok "summarise the errors"` and get a short digest back in the same terminal I am already working in. No context switching, no browser tab. That is the whole appeal for me.

## On the workflow

> Q: How do you start a session or project with it?

I run `grok init` in the folder so it picks up a `.grokrc` with my default model and output format. Then I keep a small prompt file for recurring tasks. That init step matters because every later call inherits the settings and I stop typing flags by hand.

> Q: What happens in the middle of a long working session?
​
I chain prompts with `--pipe` and `--json` so one command's output feeds the next, then re-run the whole chain with `grok replay` when a step needs tweaking. Keeping everything in a script beats typing interactively. The replay command is what keeps me sane during a messy deploy.

> Q: How do you finish or hand something off?

I write the final output to disk with `grok run --out report.md` and commit it next to the script that produced it. Colleagues can rerun the same command later. If a prompt needs to be shared, `grok export` dumps the config and inputs into one file.

## Hot takes

| Topic | Hot take |
| --- | --- |
| Interactive mode | overrated, script it instead |
| JSON output | worth learning early |
| Piping files | the real reason to use it |
| Config flags | best kept at defaults |
| Long prompts | split them whenever possible |

## Closing question

> Q: What would you tell someone starting with Grok Cli today?

Adopt the habit of putting every recurring prompt in a small `.cmd` or PowerShell file from day one, rather than retyping flags in the terminal. And set `GROK_MODEL` in your environment early so scripts do not hardcode a model name. Future you will thank you.
​
## Notes

Grok Cli is a client for xAI's Grok models; Grok and xAI are trademarks of their respective owner. This page is an independent write-up and is not affiliated with or endorsed by xAI. Behaviour may vary by version.

<!-- m:27efc11f40 -->

