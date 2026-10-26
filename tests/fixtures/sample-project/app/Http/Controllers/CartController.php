<?php

namespace App\Http\Controllers;

use App\Models\Cart;
use Illuminate\Http\Request;

class CartController extends Controller
{
    /** Tampilkan daftar Cart. */
    public function index(Request $request)
    {
        $items = Cart::query()
            ->where('active', true)
            ->orderBy('created_at', 'desc')
            ->paginate(20);

        return view('cart.index', ['items' => $items]);
    }

    public function store(Request $request)
    {
        $data = $request->validate([
            'name' => ['required', 'string', 'max:255'],
            'email' => ['nullable', 'email'],
        ]);
        $cart = Cart::create($data);

        return redirect()->route('cart.show', $cart)->with('status', "Tersimpan #{$cart->id}");
    }
}
