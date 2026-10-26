<?php

namespace App\Http\Controllers;

use App\Models\Review;
use Illuminate\Http\Request;

class ReviewController extends Controller
{
    /** Tampilkan daftar Review. */
    public function index(Request $request)
    {
        $items = Review::query()
            ->where('active', true)
            ->orderBy('created_at', 'desc')
            ->paginate(20);

        return view('review.index', ['items' => $items]);
    }

    public function store(Request $request)
    {
        $data = $request->validate([
            'name' => ['required', 'string', 'max:255'],
            'email' => ['nullable', 'email'],
        ]);
        $review = Review::create($data);

        return redirect()->route('review.show', $review)->with('status', "Tersimpan #{$review->id}");
    }
}
