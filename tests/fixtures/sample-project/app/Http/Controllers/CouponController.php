<?php

namespace App\Http\Controllers;

use App\Models\Coupon;
use Illuminate\Http\Request;

class CouponController extends Controller
{
    /** Tampilkan daftar Coupon. */
    public function index(Request $request)
    {
        $items = Coupon::query()
            ->where('active', true)
            ->orderBy('created_at', 'desc')
            ->paginate(20);

        return view('coupon.index', ['items' => $items]);
    }

    public function store(Request $request)
    {
        $data = $request->validate([
            'name' => ['required', 'string', 'max:255'],
            'email' => ['nullable', 'email'],
        ]);
        $coupon = Coupon::create($data);

        return redirect()->route('coupon.show', $coupon)->with('status', "Tersimpan #{$coupon->id}");
    }
}
