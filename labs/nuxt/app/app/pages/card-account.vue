<script setup>
const { user } = await $fetch('/api/account');
</script>

<template>
  <main>
    <h1>{{ user.name }}</h1>
    <UserCard :user="user" />
  </main>
</template>
