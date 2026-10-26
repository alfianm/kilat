<?php

namespace App\Http\Controllers;

use App\Models\Order;
use Illuminate\Http\Request;

class OrderController extends Controller
{
    /** Tampilkan daftar Order. */
    public function index(Request $request)
    {
        $items = Order::query()
            ->where('active', true)
            ->orderBy('created_at', 'desc')
            ->paginate(20);

        return view('order.index', ['items' => $items]);
    }

    public function store(Request $request)
    {
        $data = $request->validate([
            'name' => ['required', 'string', 'max:255'],
            'email' => ['nullable', 'email'],
        ]);
        $order = Order::create($data);

        return redirect()->route('order.show', $order)->with('status', "Tersimpan #{$order->id}");
    }
}
