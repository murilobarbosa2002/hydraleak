<main>
<h1>{{ $name }}</h1>
<p>{{ $orders[0]['note'] }}</p>
<livewire:password-field wire:key="update-password-form" wire:model="password" @password-saved="$refresh" />
@if ($hasIslands)
@island(name: 'total')
<p>{{ $orders[0]['total'] }}</p>
@endisland
@endif
</main>
