<script setup>
defineProps({ user: Object });
</script>

<template>
  <p>{{ user.name }}</p>
</template>
