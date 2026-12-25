# Translating CoPanda

You do not need to know how to program. A language is a folder of small text files, copied from English
and translated. A checker tells you, in plain words and with the line, if something is wrong.

You need a GitHub account and [an issue](#open-an-issue), and nothing else. Then pick one of three ways: they
are all equally good and all end in the same pull request, which is how your words reach the app.

| Way | Best if you | Install |
| :-- | :-- | :-- |
| [The GitHub website](#on-the-github-website) | change a few words, or add a language one file at a time | nothing |
| [github.dev](#in-githubdev) | want a real editor, with every file side by side, in the browser | nothing |
| [`npm run translate`](#on-your-computer) | have a copy of the repository and your own editor | Git and Node |

## Make a GitHub account

1. Go to [github.com/signup](https://github.com/signup).
2. Type your email, a password and a username. The username is public: it shows on your pull request.
3. Solve the check GitHub shows and press **Create account**.
4. GitHub emails you a code. Type it in the page, and the account is ready.

It is free. You only need it once, for any project on GitHub.

## Open an issue

Every pull request starts from an issue. [Open one](https://github.com/rgment-dev/CopyPaste/issues/new/choose) with
**New translation** or **Translation fix**, or use one that is already open for your language. Keep its number:
the pull request asks for it.

## Choose your language code

The code is the name of your folder: `fr`, `de`, `pt-BR`, `es-419`, `zh-Hant`. Use the language alone (`pt`)
when one translation serves everybody, and add the region (`pt-BR`) only when your words differ by country.
The language goes in lowercase and the region in capitals, as in these examples.

If [`locales`](locales) already has a folder for your language, translate inside it instead.

## On the GitHub website

1. Open the [`locales`](locales) folder and look at `en`. It is English, and every other language copies it.
2. **Add file**, **Create new file**, and type `locales/<code>/meta.json` as the name. Put in it:

   ```json
   { "name": "Português (Brasil)" }
   ```

   The name is the language written in its own words. It is what people see in the language selector.
3. Do the same for every file inside `en/app` and `en/shell`: create `locales/<code>/app/<same name>.json` and
   `locales/<code>/shell/<same name>.json`, paste the English text, and translate it. Every language has the
   same files as English. If you want to start small, you can leave a file as `{}`.

   GitHub saves one file at a time. For the first one it makes a fork, your own copy of the repository,
   and a branch: press **Propose changes**. Add the other files on that same branch of your fork, not
   on CoPanda's page, so they all go in one pull request.
   GitHub names the branch and suggests a message for each file. Leave them as they are.
4. When the files are there, open the pull request from your fork: **Contribute**, **Open pull request**.
   Then fill in [its title and its description](#the-title-and-the-description).

## In github.dev

github.dev is the code editor of GitHub, inside the browser. It saves nothing on your computer.

1. Sign in to GitHub, open [CoPanda](https://github.com/rgment-dev/CopyPaste) and press **Fork**, then
   **Create fork**. Your copy is where you can save; the pull request takes it back to CoPanda.
2. In your fork, press the `.` key, or change `github.com` to `github.dev` in the address. The editor opens.
3. Click the branch name at the bottom left, choose **Create new branch**, and name it, for example
   `feat/french`.
4. In the files on the left, right-click `locales`, **New Folder**, and name it with your code. Right-click
   `locales/en/app`, **Copy**, right-click your new folder, **Paste**, and do the same with `locales/en/shell`.
   Add `locales/<code>/meta.json` with the name of your language, as shown in the steps above.
5. Translate the files. Edits are kept in the browser until you commit.
6. Open **Source Control** on the left (the icon with branches), write the message
   `feat(i18n): add French`, with your language, and press **Commit & Push**.
7. Back on github.com, your fork shows the branch you just pushed: press **Compare & pull request**,
   fill in [its title and its description](#the-title-and-the-description), and press **Create pull request**.

## On your computer

With a copy of the repository and [Node](https://nodejs.org) 24 installed, from the repository's folder:

```sh
npm run translate -- fr
```

It makes `locales/fr/` with a copy of every English file and a `meta.json` waiting for the name of your
language. If the folder is already there, it changes nothing. Then it stays watching: every time you save
a file in that folder, it checks your language again and prints each problem with its file and line.
Press Ctrl+C to stop. The copied English counts as translated, so the percentage starts at 100%: what you
leave in English simply shows in English.

`npm run locales` checks every language once and prints the percentage of each. When you are done, commit
in a new branch such as `feat/french` with the message `feat(i18n): add French`, push it to your fork and
open the pull request.

## The title and the description

The title is the one line a check reads word for word, so write it over the one GitHub suggests:

- `feat(i18n): add French` for a new language, with yours in place of French
- `fix(i18n): correct the French texts` for a fix

In the description, write `Refs #` followed by the number of your issue, for example `Refs #123`.

Change only files inside `locales/`. Then the messages of your commits can say anything; with any other file
in the pull request, each of them has to follow the same form as the title.

## After the pull request

The checks wait for a maintainer to start them, the first time and after every change you push, so they may
show as waiting for a while. Then one marks each problem on its file and line, and a table shows how much of
your language is done. Fix what it marks by editing the file in the pull request.

The first time, a bot asks you to sign the [contributor agreement](CLA.md): post the comment it shows.
You keep the copyright on your words, and you sign only once.

## Fix a translation

[Open an issue](#open-an-issue) that says what is wrong. Then open the file of your language, press the pencil,
change the words, and open the pull request with [its title and its description](#the-title-and-the-description).

## What to change, and what not

Each line looks like this:

```json
"greeting": "Hello, {{name}}",
```

- **Translate only what is on the right**, between the quotes.
- **Do not change the left side** (`"greeting"`). It is how the app finds the text.
- **Keep every `{{word}}` exactly as it is**, braces and spelling included. The app puts a name, a
  number or a date there. You can move it anywhere in the sentence.
- **Keep the quotes, the commas and the braces** of the file. The checker points to the line when
  one is missing.
- **Plural keys end in `_one`, `_other`**, and some languages also `_few`, `_many`, `_two` or `_zero`.
  Do not rename them. Write the forms your language uses, each with `{{count}}`. English only has `_one` and
  `_other`; a language like Polish may add `_few` and `_many`, and one like Chinese may keep only `_other`.
- **Do not translate brand names** such as CoPanda or Windows.
- Keep it short: space in the window is limited. Use a neutral tone, and address the reader informally.

## You do not have to finish

A text you leave out shows in another language instead, so a partial translation works. Each
missing text looks in this order and shows the first one that exists:

1. your folder, for example `pt-BR`
2. the language without the region, `pt`
3. `en`, English, which always has everything

So a regional folder can hold only the words that differ. If `es-CL` has the same files with `{}` inside, it
says everything the same as `es`. The checker lists the texts still missing as warnings, and they
do not stop the pull request.

## The Windows installer

`shell/installer.json` holds the words of the Windows installer. Translate it like any other file, and keep
each `\n`: it starts a new line in the message. The installer exists in a language only when
[NSIS](https://github.com/nsis-dev/nsis/tree/master/Contrib/Language%20files), the tool that builds it,
knows that language; otherwise it shows in English, and the rest of the app is still in yours.

## What stops a pull request

These are errors, and the checker shows each with its file and line:

- a file that English has and your folder does not, or the other way round
- a file that is not valid JSON, for example a missing comma or quote
- a key that English does not have, which is usually a typo in the key
- a `{{word}}` that is lost, added or misspelled
- a `meta.json` without `name`
- a folder whose name is not a language code, such as `pt-br` or `french`

## How CoPanda picks a language

CoPanda follows the language of your computer. To use another one, open **Settings**, **General**, and pick
it under **Language**; **System** goes back to following the computer.

When it follows the computer, a Spanish system, from any country, gets Spanish, and a system in a language
that has no folder yet gets English. Chinese is chosen by its script:

| Your system says | You get |
| :-- | :-- |
| `zh`, `zh-CN`, `zh-SG`, `zh-MY` | Simplified Chinese |
| `zh-TW`, `zh-HK`, `zh-MO` | Traditional Chinese |

A script written in the code wins over the region: `zh-Hans-TW` gets Simplified Chinese and `zh-Hant-CN`
gets Traditional Chinese. Capitals do not matter, and `zh_TW` is read the same as `zh-TW`.

The `#` filters of the search are not tied to the language on screen: the words of every language work at
once. `#图片`, `#文件夹` and `#代码`, or `#圖片`, `#資料夾` and `#程式碼`, find images, folders and code even
with the app in English or Spanish. Each language lists its words in `shell/search.json`, with commas between
synonyms.

## Translators

| Language | Tag | Status | Translated by |
| :-- | :-- | :-- | :-- |
| English | `en` | Complete | [@rgment-dev](https://github.com/rgment-dev) |
| Spanish | `es` | Complete | [@rgment-dev](https://github.com/rgment-dev) |
| Simplified Chinese | `zh-Hans` | Complete | [@omiyilove](https://github.com/omiyilove) |
| Traditional Chinese | `zh-Hant` | Complete | [@omiyilove](https://github.com/omiyilove) |
