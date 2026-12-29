<?php

namespace App\Livewire;

use Illuminate\Contracts\View\View;
use Livewire\Component;

class LazyOrders extends Component
{
    public array $orders = [];

    public function mount(array $customer): void
    {
        $this->orders = [
            [
                'id' => 104,
                'customer' => $customer,
            ],
        ];
    }

    public function render(): View
    {
        return view('livewire.lazy-orders');
    }
}
