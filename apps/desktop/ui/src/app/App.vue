<script setup lang="ts">
import { onMounted } from "vue";
import { useAppStore } from "../stores/app";

const store = useAppStore();

onMounted(() => {
  void store.bootstrap();
});
</script>

<template>
  <main class="shell">
    <header class="brand">
      <h1>StarQuake</h1>
      <p class="tag">3.0 · Tauri + Vue · M0 骨架</p>
    </header>

    <section v-if="store.loading" class="card">正在连接 Rust…</section>
    <section v-else-if="store.error" class="card err">{{ store.error }}</section>
    <section v-else class="card">
      <h2>app.ping</h2>
      <pre>{{ store.ping }}</pre>
      <h2>config.get</h2>
      <pre>{{ store.config }}</pre>
    </section>
  </main>
</template>

<style>
:root {
  color-scheme: dark;
  font-family: "Segoe UI", "PingFang SC", "Microsoft YaHei", sans-serif;
  background: #0b1220;
  color: #e8eefc;
}

body {
  margin: 0;
}

.shell {
  min-height: 100vh;
  padding: 2.5rem 2rem;
  background:
    radial-gradient(900px 400px at 10% -10%, #1b3a5f55, transparent),
    radial-gradient(700px 360px at 90% 0%, #12324a44, transparent),
    #0b1220;
}

.brand h1 {
  margin: 0;
  font-size: 2.4rem;
  letter-spacing: 0.04em;
}

.tag {
  margin: 0.4rem 0 1.5rem;
  opacity: 0.72;
}

.card {
  max-width: 720px;
  padding: 1.25rem 1.4rem;
  border: 1px solid #2a3b55;
  border-radius: 12px;
  background: #121a2bcc;
}

.card.err {
  border-color: #7a3040;
  color: #ffb4c0;
}

.card h2 {
  margin: 0.75rem 0 0.35rem;
  font-size: 0.95rem;
  opacity: 0.8;
}

.card h2:first-child {
  margin-top: 0;
}

pre {
  margin: 0;
  white-space: pre-wrap;
  word-break: break-word;
  font-size: 0.85rem;
  line-height: 1.45;
}
</style>
