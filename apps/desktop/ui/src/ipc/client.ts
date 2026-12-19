import { invoke } from "@tauri-apps/api/core";
import type { ConfigView, PingResponse } from "./types";

/** 对应文档 app.ping */
export function appPing(): Promise<PingResponse> {
  return invoke<PingResponse>("app_ping");
}

/** 对应文档 config.get */
export function configGet(): Promise<ConfigView> {
  return invoke<ConfigView>("config_get");
}
