<?php

namespace App\Http\Controllers;

use App\Models\Asset;
use Illuminate\Http\Request;

class AssetController extends Controller
{
    /** Tampilkan daftar Asset. */
    public function index(Request $request)
    {
        $items = Asset::query()
            ->where('active', true)
            ->orderBy('created_at', 'desc')
            ->paginate(20);

        return view('asset.index', ['items' => $items]);
    }

    public function store(Request $request)
    {
        $data = $request->validate([
            'name' => ['required', 'string', 'max:255'],
            'email' => ['nullable', 'email'],
        ]);
        $asset = Asset::create($data);

        return redirect()->route('asset.show', $asset)->with('status', "Tersimpan #{$asset->id}");
    }
}
