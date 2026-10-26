<template>
  <div class="panel" :class="{ active: isActive }">
    <h2>{{ title.toUpperCase() }}</h2>
    <button @click="count++" :disabled="count > 10">Klik {{ count }}</button>
    <ul v-if="items.length">
      <li v-for="item in items" :key="item.id">{{ item.name }}</li>
    </ul>
  </div>
</template>

<script setup lang="ts">
import { ref, computed } from "vue";

const props = defineProps<{ title: string; items: { id: number; name: string }[] }>();
const count = ref(0);
const isActive = computed(() => props.items.length > 0);
</script>

<style scoped>
.panel { display: flex; gap: 8px; color: #333; }
</style>
