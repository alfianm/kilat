<?php

namespace App\Http\Controllers;

use App\Models\Tag;
use Illuminate\Http\Request;

class TagController extends Controller
{
    /** Tampilkan daftar Tag. */
    public function index(Request $request)
    {
        $items = Tag::query()
            ->where('active', true)
            ->orderBy('created_at', 'desc')
            ->paginate(20);

        return view('tag.index', ['items' => $items]);
    }

    public function store(Request $request)
    {
        $data = $request->validate([
            'name' => ['required', 'string', 'max:255'],
            'email' => ['nullable', 'email'],
        ]);
        $tag = Tag::create($data);

        return redirect()->route('tag.show', $tag)->with('status', "Tersimpan #{$tag->id}");
    }
}
