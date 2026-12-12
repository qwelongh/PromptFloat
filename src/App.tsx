import { getCurrentWindow } from "@tauri-apps/api/window";
import PanelApp from "./panel/PanelApp";
import EdgeTriggerApp from "./edge/EdgeTriggerApp";

function currentLabel(): string {
  try {
    return getCurrentWindow().label;
  } catch {
    return "panel";
  }
}

export default function App() {
  const label = currentLabel();
  if (label.startsWith("edge-")) {
    return <EdgeTriggerApp />;
  }
  return <PanelApp />;
}