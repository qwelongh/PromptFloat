import { useCallback } from "react";
import { call } from "../lib/tauri";

export default function EdgeTriggerApp() {
  const hover = useCallback(() => {
    void call("edge_hover").catch(() => undefined);
  }, []);

  return (
    <div
      className="edge-trigger"
      aria-label="鼠标移入展开 PromptFloat"
      onPointerEnter={hover}
    >
      <div className="edge-trigger-glow" />
      <div className="edge-trigger-notch" />
    </div>
  );
}