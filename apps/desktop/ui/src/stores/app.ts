import { defineStore } from "pinia";
import { ref } from "vue";
import { appPing, configGet } from "../ipc/client";
import type { ConfigView, PingResponse } from "../ipc/types";

export const useAppStore = defineStore("app", () => {
  const ping = ref<PingResponse | null>(null);
  const config = ref<ConfigView | null>(null);
  const error = ref<string | null>(null);
  const loading = ref(false);

  async function bootstrap() {
    loading.value = true;
    error.value = null;
    try {
      ping.value = await appPing();
      config.value = await configGet();
    } catch (e) {
      error.value = e instanceof Error ? e.message : String(e);
    } finally {
      loading.value = false;
    }
  }

  return { ping, config, error, loading, bootstrap };
});
