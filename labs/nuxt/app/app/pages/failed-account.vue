<script setup>
const { error } = await useFetch('/api/failed-account');
</script>

<template>
  <main>
    <h1>{{ error.statusMessage }}</h1>
  </main>
</template>
