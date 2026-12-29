<?php

namespace App\Livewire;

use App\Models\User;
use Illuminate\Contracts\View\View;
use Illuminate\Support\Collection;
use Livewire\Component;

class LeakyAccount extends Component
{
    public array $user = [];

    public array $orders = [];

    public Collection $contacts;

    public AccountForm $form;

    public User $owner;

    public function mount(): void
    {
        $this->user = User::fictional()->toArray();
        $this->orders = [
            [
                'id' => 104,
                'total' => 149.9,
                'note' => 'Entrega "expressa" & troca d\'água <manhã>',
                'customer' => User::fictional()->fill(['is_admin' => true])->toArray(),
            ],
        ];
        $this->contacts = collect([User::fictional()->only('name', 'email')]);
        $this->form->fill(User::fictional()->only('name', 'document'));
        $this->owner = User::fictional();
        $this->dispatch('account-opened', user: User::fictional()->only('email', 'remember_token'));
    }

    public function render(): View
    {
        return view('livewire.account');
    }
}
