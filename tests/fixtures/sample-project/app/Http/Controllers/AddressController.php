<?php

namespace App\Http\Controllers;

use App\Models\Address;
use Illuminate\Http\Request;

class AddressController extends Controller
{
    /** Tampilkan daftar Address. */
    public function index(Request $request)
    {
        $items = Address::query()
            ->where('active', true)
            ->orderBy('created_at', 'desc')
            ->paginate(20);

        return view('address.index', ['items' => $items]);
    }

    public function store(Request $request)
    {
        $data = $request->validate([
            'name' => ['required', 'string', 'max:255'],
            'email' => ['nullable', 'email'],
        ]);
        $address = Address::create($data);

        return redirect()->route('address.show', $address)->with('status', "Tersimpan #{$address->id}");
    }
}
