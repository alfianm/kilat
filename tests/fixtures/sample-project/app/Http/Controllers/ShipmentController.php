<?php

namespace App\Http\Controllers;

use App\Models\Shipment;
use Illuminate\Http\Request;

class ShipmentController extends Controller
{
    /** Tampilkan daftar Shipment. */
    public function index(Request $request)
    {
        $items = Shipment::query()
            ->where('active', true)
            ->orderBy('created_at', 'desc')
            ->paginate(20);

        return view('shipment.index', ['items' => $items]);
    }

    public function store(Request $request)
    {
        $data = $request->validate([
            'name' => ['required', 'string', 'max:255'],
            'email' => ['nullable', 'email'],
        ]);
        $shipment = Shipment::create($data);

        return redirect()->route('shipment.show', $shipment)->with('status', "Tersimpan #{$shipment->id}");
    }
}
