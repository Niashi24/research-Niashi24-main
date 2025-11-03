# Capstone Research Deadline

This is a simple desktop app made using Tauri and React. Tauri is a desktop framework similar to electron that allows you to run a web app made in a given framework (React, Vue, Svelte, etc.) as a desktop app using the platform's native web browser. It also gives you a Rust backend to develop on that runs locally alongside the app that you can communicate to through commands, called using an `invoke` function in JavaScript/TypeScript. Much of the business logic of the app (database connection, date/time logic) is within the Rust part of the app, and is shared with the React part of the app as a frontend.

The app uses a local Sqlite database to store the "entries" of time spent working or taking a break.

## Build

Install Node.js: https://nodejs.org/.

Install Tauri: https://tauri.app/start/prerequisites/.

Run with either

`npm run tauri dev`

or

`cargo tauri dev`

## Showcase Video

https://youtu.be/D1b_O1xJXLo