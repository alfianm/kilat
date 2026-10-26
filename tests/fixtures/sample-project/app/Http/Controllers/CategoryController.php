<?php

namespace App\Http\Controllers;

use App\Models\Category;
use Illuminate\Http\Request;

class CategoryController extends Controller
{
    /** Tampilkan daftar Category. */
    public function index(Request $request)
    {
        $items = Category::query()
            ->where('active', true)
            ->orderBy('created_at', 'desc')
            ->paginate(20);

        return view('category.index', ['items' => $items]);
    }

    public function store(Request $request)
    {
        $data = $request->validate([
            'name' => ['required', 'string', 'max:255'],
            'email' => ['nullable', 'email'],
        ]);
        $category = Category::create($data);

        return redirect()->route('category.show', $category)->with('status', "Tersimpan #{$category->id}");
    }
}
