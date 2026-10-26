<?php

namespace App\Http\Controllers;

use App\Models\Course;
use Illuminate\Http\Request;

class CourseController extends Controller
{
    /** Tampilkan daftar Course. */
    public function index(Request $request)
    {
        $items = Course::query()
            ->where('active', true)
            ->orderBy('created_at', 'desc')
            ->paginate(20);

        return view('course.index', ['items' => $items]);
    }

    public function store(Request $request)
    {
        $data = $request->validate([
            'name' => ['required', 'string', 'max:255'],
            'email' => ['nullable', 'email'],
        ]);
        $course = Course::create($data);

        return redirect()->route('course.show', $course)->with('status', "Tersimpan #{$course->id}");
    }
}
