<script setup>
const { data: account } = await useFetch('/api/safe-account');
const theme = useState('theme', () => 'claro');
</script>

<template>
  <AccountScreen v-bind="account" :data-theme="theme" />
</template>
