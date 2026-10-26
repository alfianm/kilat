<?php

namespace App\Http\Controllers;

use App\Models\Quiz;
use Illuminate\Http\Request;

class QuizController extends Controller
{
    /** Tampilkan daftar Quiz. */
    public function index(Request $request)
    {
        $items = Quiz::query()
            ->where('active', true)
            ->orderBy('created_at', 'desc')
            ->paginate(20);

        return view('quiz.index', ['items' => $items]);
    }

    public function store(Request $request)
    {
        $data = $request->validate([
            'name' => ['required', 'string', 'max:255'],
            'email' => ['nullable', 'email'],
        ]);
        $quiz = Quiz::create($data);

        return redirect()->route('quiz.show', $quiz)->with('status', "Tersimpan #{$quiz->id}");
    }
}
