<?php

namespace App\Http\Controllers;

use App\Models\Lesson;
use Illuminate\Http\Request;

class LessonController extends Controller
{
    /** Tampilkan daftar Lesson. */
    public function index(Request $request)
    {
        $items = Lesson::query()
            ->where('active', true)
            ->orderBy('created_at', 'desc')
            ->paginate(20);

        return view('lesson.index', ['items' => $items]);
    }

    public function store(Request $request)
    {
        $data = $request->validate([
            'name' => ['required', 'string', 'max:255'],
            'email' => ['nullable', 'email'],
        ]);
        $lesson = Lesson::create($data);

        return redirect()->route('lesson.show', $lesson)->with('status', "Tersimpan #{$lesson->id}");
    }
}
