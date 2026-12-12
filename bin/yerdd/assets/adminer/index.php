<?php
$yerdLogin = isset($_SERVER['YERD_WEB_TOOL_LOGIN']) ? $_SERVER['YERD_WEB_TOOL_LOGIN'] : null;
unset($_SERVER['YERD_WEB_TOOL_LOGIN']);

/**
 * Yerd's Adminer entry point. The Yerd daemon writes this file and overwrites
 * any edit to it.
 *
 * Every request to the Adminer web tool runs this script. yerd-proxy sets the
 * YERD_WEB_TOOL_LOGIN FastCGI param only on the one request that redeemed a
 * one-click login token; a request header can never set it (headers arrive as
 * HTTP_*). That request becomes Adminer's own login POST for the bound driver,
 * server, username and database, with an empty password, and the Yerd plugin
 * then lets this session, and only this session, in without a password. Any
 * other request, including a plain visit, sees Adminer's normal login form.
 *
 * adminer_object() replaces Adminer's adminer-plugins.php autoloading, so the
 * plugin set never depends on PHP-FPM's working directory.
 */
$yerdAuth = is_string($yerdLogin) ? json_decode($yerdLogin, true) : null;
if (
    is_array($yerdAuth)
    && isset($yerdAuth['driver'], $yerdAuth['server'], $yerdAuth['username'], $yerdAuth['db'])
    && is_string($yerdAuth['driver'])
    && is_string($yerdAuth['server'])
    && is_string($yerdAuth['username'])
    && is_string($yerdAuth['db'])
) {
    $_POST = array(
        'auth' => array(
            'driver' => $yerdAuth['driver'],
            'server' => $yerdAuth['server'],
            'username' => $yerdAuth['username'],
            'password' => '',
            'db' => $yerdAuth['db'],
        ),
    );
    define('YERD_TOKEN_LOGIN', true);
}
unset($yerdLogin, $yerdAuth);

function adminer_object()
{
    require_once __DIR__ . '/yerd-adminer-plugin.php';
    return new \Adminer\Plugins(array(new YerdAdminerLogin()));
}

require __DIR__ . '/../../tools/adminer/adminer.php';
