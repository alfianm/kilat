<?php

namespace App\Http\Controllers;

use App\Models\Product;
use Illuminate\Http\Request;

class ProductController extends Controller
{
    /** Tampilkan daftar Product. */
    public function index(Request $request)
    {
        $items = Product::query()
            ->where('active', true)
            ->orderBy('created_at', 'desc')
            ->paginate(20);

        return view('product.index', ['items' => $items]);
    }

    public function store(Request $request)
    {
        $data = $request->validate([
            'name' => ['required', 'string', 'max:255'],
            'email' => ['nullable', 'email'],
        ]);
        $product = Product::create($data);

        return redirect()->route('product.show', $product)->with('status', "Tersimpan #{$product->id}");
    }
}
