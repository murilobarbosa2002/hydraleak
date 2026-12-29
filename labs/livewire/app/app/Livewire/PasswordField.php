<?php

namespace App\Livewire;

use Illuminate\Contracts\View\View;
use Livewire\Attributes\Modelable;
use Livewire\Component;

class PasswordField extends Component
{
    #[Modelable]
    public string $value = '';

    public function render(): View
    {
        return view('livewire.password-field');
    }
}
