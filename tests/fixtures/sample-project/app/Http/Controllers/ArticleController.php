<?php

namespace App\Http\Controllers;

use App\Models\Article;
use Illuminate\Http\Request;

class ArticleController extends Controller
{
    /** Tampilkan daftar Article. */
    public function index(Request $request)
    {
        $items = Article::query()
            ->where('active', true)
            ->orderBy('created_at', 'desc')
            ->paginate(20);

        return view('article.index', ['items' => $items]);
    }

    public function store(Request $request)
    {
        $data = $request->validate([
            'name' => ['required', 'string', 'max:255'],
            'email' => ['nullable', 'email'],
        ]);
        $article = Article::create($data);

        return redirect()->route('article.show', $article)->with('status', "Tersimpan #{$article->id}");
    }
}
