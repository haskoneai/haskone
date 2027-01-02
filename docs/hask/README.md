# hask

hask is an AI assistant that talks to any model: free ones, paid ones with your own keys, or one that runs on your computer. Today it is the **hask** page in haskone, and it needs haskone AI, the model router that comes with haskone. An app of its own is planned; until then, getting haskone gets you hask.

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../../docs/images/guide/hask-en-dark.png">
<img src="../../docs/images/guide/hask-en-light.png" alt="The hask page before a question is asked: hask’s face, four ways to begin a chat, and the message box with the choice of model">
</picture>

## Chatting

Open **hask** in the navigation. While haskone AI is stopped, the page has a **Start haskone AI** button. Enter sends the message, and Shift+Enter starts a new line. A new chat offers a few ways to begin: a click puts the start of the question into the message box, for you to finish. hask's face looks toward the pointer and blinks; it stays still when Windows is set to show fewer animations. While an answer is being written, a small face stands by it.

Each answer names the model that gave it. **Copy** and **Ask again** are under the answer: asking again replaces the last answer, with the model chosen now. **Continue in a copy** is under every answer. It makes a new chat with everything up to that answer and opens it, so you can take the conversation another way. The chat you copied stays as it was, and the copy has its title with a number, such as “Tea (2)”. To change a question, copy the chat at the answer before it and ask anew. **Stop** ends an answer that is being written, and **New chat** starts another.

Your chats are listed on the left, the latest first. Click one to read it or go on with it; the bin beside it deletes it after asking. **Search chats** above the list finds words in the titles and in what was said: the list shows only the chats with all the words in one message or in the title, with a little of the text around them, and a click opens the chat at that message. The search runs on this computer, and capitals make no difference. The [dashboard](../guide/ai.md#the-dashboard-in-the-browser) shows the same chats, so you can begin in one and go on in the other. In a narrow window the list is hidden: **Chats** shows and hides it.

## Attaching Files

The paperclip at the bottom left of the message box attaches files to your next message. You can also drop files on the page, or paste a picture or files copied in File Explorer with Ctrl+V. A message takes up to five files:

- **Text files** of any kind, such as notes, logs, code or CSV: their text goes into the message, up to 500 KB in all.
- **PDFs** up to 20 MB, as their text. A scanned PDF holds only pictures of its pages and has no text to read: attach pictures of the pages instead. A PDF that needs a password cannot be read.
- **Pictures**, such as a screenshot of an error. They are made smaller, to 1024 pixels at most, and what a camera stores in a photo, such as the place, is left out.

Attached files show above the message box until you send or remove them, and a line under the box says where they go: to the provider of the model that answers, or nowhere when a model on this computer is chosen. Pictures need a model that can see them. **Automatic** picks one by itself; if the model you chose cannot, the page says so and waits for you to choose another.

The dashboard takes the same files, with the **+** button in its message box.

## Exporting and Importing Chats

The **⋯** button at the top of the hask page saves chats as files and brings chats in:

- **Export as Markdown** makes a text to read, print or paste elsewhere. In place of each picture it has a line that says so.
- **Export as JSON** keeps everything, pictures included, and can be imported again, here or on another computer with haskone.
- **Import chats…** takes haskone's own JSON export and ChatGPT's data export: choose the ZIP file ChatGPT gives you, or the `conversations.json` inside it. Nothing of the file leaves this computer.

Both kinds of export take the chat shown or all chats. An exported file is not encrypted, so keep it where you would keep the chats themselves.

An import adds to your chats and changes none of them. A chat that is already saved with the same title and the same messages is left out, so importing a file twice does no harm. Imported chats keep their order, but show the time of the import, because haskone AI sets that time itself. From ChatGPT come the questions and answers as its page last showed them, with the model that answered. Pictures, files and earlier versions of an answer stay behind.

The dashboard has the same menu beside **Search chats**. It takes files up to 32 MB; import a larger one in the app, which reads up to 400 MB of chats. After an import there, **Show them** reloads the page with the new chats.

## Choosing a Model

The button at the bottom left of the message box names the model asked. **Automatic** lets haskone AI pick one for each question. The list has every model that is ready, each with its providers and what it costs. Search it by model or provider, or show only free or paid models. The arrow keys and Enter work too. **Manage models** opens the Models tab.

Models come from haskone AI: see [Models](../guide/ai.md#models) and [Keys](../guide/ai.md#keys) for adding providers and keys, and [Local models](../guide/ai.md#local-models) for models that run on this computer without the internet.

## Pausing

The switch at the top of the Intelligence page pauses all AI on this computer, hask included: see [Pausing all AI](../guide/ai.md#pausing-all-ai).

## Privacy

Your messages and the files you attach go to the provider of the model that answers, or stay on this computer when a local model answers. haskone AI saves your chats, with the text and pictures you attached, on this computer, not encrypted, until you delete them. Provider keys are stored encrypted by haskone AI on this computer and sent only to their provider. See the [privacy policy](../../PRIVACY.md).

## License

hask is part of haskone's source and shares its license, AGPL-3.0.
