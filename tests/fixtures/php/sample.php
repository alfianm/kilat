<!DOCTYPE html>
<html>
<body class="app">
<?php

namespace App\Http\Controllers;

use App\Models\User;

/** Controller contoh. */
final class UserController extends Controller
{
    private const LIMIT = 20;

    public function index(Request $request): array
    {
        $users = User::query()->where('active', true)->limit(self::LIMIT)->get();
        foreach ($users as $user) {
            echo "Halo {$user->name}\n";
        }
        return ['count' => count($users), 'ok' => $request !== null];
    }
}
?>
<p id="footer">Selesai</p>
</body>
</html>
