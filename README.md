# Strava Heatmap

Strava Heatmap is a local-first desktop app for turning a Strava export archive into a private activity map. Import the `.zip` archive downloaded from Strava, and the app parses supported GPS activities on your machine, stores them locally, and displays route lines plus heatmap intensity for repeated training areas.

The app is built with Tauri 2, React, TypeScript, Vite, MapLibre GL JS, Rust, and SQLite.

## What It Does

- Imports a Strava export `.zip` file from the desktop app.
- Reads Strava activity metadata from `activities.csv`.
- Parses GPX activity route files locally in the Rust backend.
- Stores imported activities, GPS points, simplified route geometry, and import summaries in a local SQLite database.
- Displays imported routes on a MapLibre map.
- Shows heatmap intensity from sampled GPS points.
- Lists activities in a sidebar and filters the list to the currently visible map area.
- Lets you hover or click routes to inspect activity details such as sport type, date, distance, duration, elevation, heart rate, Strava ID, and source file.
- Lets you delete all imported local data from the settings modal.

Current import support is GPX-first. TCX and FIT files may be present in a Strava export, but they are not the main supported path yet and may be reported as unsupported or skipped.

## Privacy Model

Activity import, parsing, and storage happen locally. The app does not require a Strava account, OAuth login, cloud storage, or a remote backend.

Imported activity data is stored in the app data directory as a SQLite database named `strava-heatmap.sqlite3`.

Note: the current map view uses a remote CARTO basemap style through MapLibre, so map tiles/style assets may be fetched from the network. Your imported route coordinates are not uploaded by the app for processing.

## Requirements

- Node.js and npm
- Rust and Cargo
- Tauri system dependencies for your operating system

For platform-specific Tauri prerequisites, see the official Tauri setup guide:
https://v2.tauri.app/start/prerequisites/

## Install

From the repository root:

```sh
npm install
```

## Run The Desktop App

Start the Tauri development app:

```sh
npm run tauri dev
```

This starts the Vite frontend and opens the native Tauri desktop window.

## Run The Frontend Only

For quick React/Vite UI work without the Tauri shell:

```sh
npm run dev
```

This serves the frontend in a browser. Features that depend on Tauri commands, native dialogs, or the local SQLite backend require `npm run tauri dev`.

## Build

Build the frontend:

```sh
npm run build
```

Build the packaged Tauri app:

```sh
npm run tauri build
```

## How To Use

1. Download your Strava account export from Strava.
2. Run the app with `npm run tauri dev`.
3. Choose the Strava export `.zip` when prompted.
4. Wait for the local import to finish.
5. Explore the route map, heatmap, sidebar activity list, and activity detail modal.

If you need to clear imported data, open settings in the app and choose the reset/delete option.

## Development Notes

Frontend entry points:

- `src/main.tsx`
- `src/App.tsx`
- `src/components/`
- `src/lib/tauri.ts`

Rust/Tauri backend:

- `src-tauri/src/lib.rs`
- `src-tauri/src/commands.rs`
- `src-tauri/src/importer.rs`
- `src-tauri/src/storage.rs`
- `src-tauri/src/models.rs`

Useful commands:

```sh
npm run dev
npm run build
npm run tauri dev
npm run tauri build
```

Keep heavy data work in Rust and keep React focused on UI, map rendering, and user interaction.
