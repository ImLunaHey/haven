import type { Automation, Home, Scene } from "./types";
export type AppData = {
  home: Home;
  scenes: Scene[];
  automations: Automation[];
};
