<?php

namespace App\Http\Controllers;

use App\Models\Device;
use Illuminate\Http\Request;

class DeviceController extends Controller
{
    /** Tampilkan daftar Device. */
    public function index(Request $request)
    {
        $items = Device::query()
            ->where('active', true)
            ->orderBy('created_at', 'desc')
            ->paginate(20);

        return view('device.index', ['items' => $items]);
    }

    public function store(Request $request)
    {
        $data = $request->validate([
            'name' => ['required', 'string', 'max:255'],
            'email' => ['nullable', 'email'],
        ]);
        $device = Device::create($data);

        return redirect()->route('device.show', $device)->with('status', "Tersimpan #{$device->id}");
    }
}
