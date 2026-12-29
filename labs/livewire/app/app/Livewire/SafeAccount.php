<?php

namespace App\Livewire;

use App\Models\User;
use Illuminate\Contracts\View\View;
use Livewire\Component;
use Livewire\Features\SupportIslands\SupportIslands;

class SafeAccount extends Component
{
    public string $name = '';

    public string $password = '';

    public array $orders = [];

    public User $owner;

    public function mount(): void
    {
        $this->name = User::fictional()->name;
        $this->orders = [
            [
                'id' => 104,
                'total' => 149.9,
                'note' => 'Entrega "expressa" & troca d\'água <manhã>',
            ],
        ];
        $this->owner = User::fictional();
    }

    public function render(): View
    {
        return view('livewire.safe-account', ['hasIslands' => class_exists(SupportIslands::class)]);
    }
}
