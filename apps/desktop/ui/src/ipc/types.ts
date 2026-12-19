/** 与 Rust IPC 对齐的前端类型（M0 手写；后续可由 schema 生成）。 */

export const SCHEMA_VERSION = 1 as const;

export type HealthStatus = "正常" | "波动" | "异常";

export interface PingResponse {
  schema_version: number;
  ok: boolean;
  version: string;
  log_path: string | null;
}

export interface ConfigView {
  schema_version: number;
  config_version: number;
  app_name: string;
  /** 脱敏后的令牌预览，例如 at_**** */
  jian_token_masked: string | null;
  log_path: string | null;
}
