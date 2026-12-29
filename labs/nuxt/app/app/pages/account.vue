<script setup>
const { data: account } = await useFetch('/api/account');
const accessToken = useState('accessToken', () => 'token-ficticio-do-lab-do-nuxt');
</script>

<template>
  <AccountScreen v-bind="account" :data-ready="Boolean(accessToken)" />
</template>
