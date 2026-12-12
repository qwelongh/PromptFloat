export type DockSide = "left" | "right";

export interface Settings {
  dockSide: DockSide;
  triggerWidth: number;
  panelWidth: number;
  panelHeight: number;
  animationMs: number;
  autoHideDelayMs: number;
  autoHide: boolean;
  pinned: boolean;
  alwaysOnTop: boolean;
  theme: "dark" | "light" | "system";
  panelOpacity: number;
  startHidden: boolean;
  providerName: string;
  apiBaseUrl: string;
  modelName: string;
  temperature: number;
  stream: boolean;
  defaultCity: string;
  launchAtStartup: boolean;
  globalShortcut: string;
  trayEnabled: boolean;
}

export interface WindowSnapshot {
  panelVisible: boolean;
  panelReady: boolean;
  pinned: boolean;
  alwaysOnTop: boolean;
  animating: boolean;
  dockSide: DockSide;
  edgeHover: boolean;
}

export interface MonitorInfo {
  left: number;
  top: number;
  width: number;
  height: number;
  scaleFactor: number;
  primary: boolean;
}

export interface AppInfo {
  name: string;
  version: string;
  platform: string;
  arch: string;
  tauriVersion: string;
}

export interface DocumentRecord {
  id: string;
  title: string;
  contentJson: string;
  contentText: string;
  markdown: string;
  createdAt: number;
  updatedAt: number;
}

export interface DocumentSummary {
  id: string;
  title: string;
  preview: string;
  updatedAt: number;
}

export interface WeatherNow {
  city: string;
  country?: string;
  temperature: number;
  apparentTemperature: number;
  humidity: number;
  weatherCode: number;
  windSpeed: number;
  updatedAt: string;
  description: string;
}

export interface ChatMessage {
  id: string;
  role: "user" | "assistant";
  content: string;
  createdAt: number;
}

export interface TimeInfo {
  iso: string;
  date: string;
  time: string;
  weekday: string;
  timezone: string;
  timestamp: number;
}
