<?php

namespace App\Livewire;

use Illuminate\Contracts\View\View;
use Livewire\Component;

class WrappedAccount extends Component
{
    public string $title = 'Conta';

    public function render(): View
    {
        return view('livewire.wrapped-account');
    }
}
