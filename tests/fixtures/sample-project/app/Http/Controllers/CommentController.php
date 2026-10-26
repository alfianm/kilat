<?php

namespace App\Http\Controllers;

use App\Models\Comment;
use Illuminate\Http\Request;

class CommentController extends Controller
{
    /** Tampilkan daftar Comment. */
    public function index(Request $request)
    {
        $items = Comment::query()
            ->where('active', true)
            ->orderBy('created_at', 'desc')
            ->paginate(20);

        return view('comment.index', ['items' => $items]);
    }

    public function store(Request $request)
    {
        $data = $request->validate([
            'name' => ['required', 'string', 'max:255'],
            'email' => ['nullable', 'email'],
        ]);
        $comment = Comment::create($data);

        return redirect()->route('comment.show', $comment)->with('status', "Tersimpan #{$comment->id}");
    }
}
