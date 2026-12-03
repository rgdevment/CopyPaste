# Translating CoPanda

You do not need to know how to program. A language is a folder of small text files, and you can make
all of it from the GitHub website. A checker tells you, in plain words and with the line, if
something is wrong.

## Add a new language

1. Open the [`locales`](locales) folder and look at `en`. It is English, and every other language copies it.
2. Choose your folder name, the language code: `fr`, `de`, `pt-BR`, `es-CL`, `zh-Hant`. Use the language
   alone (`pt`) when one translation serves everybody, and add the region (`pt-BR`) only when your words
   differ by country.
3. **Add file**, **Create new file**, and type `locales/<code>/meta.json` as the name. Put in it:

   ```json
   { "name": "Português (Brasil)" }
   ```

   The name is the language written in its own words. It is what people see in the language selector.
4. Do the same for every file inside `en/app` and `en/shell`: create `locales/<code>/app/<same name>.json` and
   `locales/<code>/shell/<same name>.json`, paste the English text, and translate it. Every language has the
   same files as English. If you want to start small, you can leave a file as `{}`.
5. **Commit changes**, choose to create a new branch, and open the pull request.

The check runs on its own. It marks each problem on the file and line, and a table shows how much of
your language is done. Fix what it marks by editing the file in the pull request, and it runs again.

## Fix a translation

Open the file of your language, press the pencil, change the words, and open the pull request.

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

## Check it on your computer

If you work with a copy of the repository and have Node installed:

```sh
npm run locales
```

It prints the same messages and the percentage of each language.
