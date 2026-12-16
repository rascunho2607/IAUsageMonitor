import { getCurrentWindow } from "@tauri-apps/api/window";
import "@fontsource/inter/400.css";
import "@fontsource/inter/500.css";
import "@fontsource/inter/600.css";
import React from "react";
import ReactDOM from "react-dom/client";
import App from "./App";
import { DesktopPetApp } from "./components/mascot/DesktopPetApp";
import "./components/mascot/mascot.css";
import "./styles.css";

const isPetWindow =
  new URLSearchParams(window.location.search).get("window") === "pet" ||
  getCurrentWindow().label === "mascot-pet";

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>{isPetWindow ? <DesktopPetApp /> : <App />}</React.StrictMode>,
);
