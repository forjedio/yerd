<?php

/**
 * Yerd's Adminer plugin. The Yerd daemon writes this file and overwrites any
 * edit to it.
 *
 * Grants a passwordless login only to a session that redeemed a one-click
 * login token, and only for the exact driver, server and username the token
 * was minted for. Every other path returns null, so Adminer's own checks,
 * including its refusal of an empty password, stay in charge.
 *
 * The constructor runs after Adminer has started the session. On the token
 * request (YERD_TOKEN_LOGIN, defined by index.php) it marks the session, and
 * verifyLoginToken() lets that one synthesised login skip the login form's
 * CSRF token. A logout clears the mark only when Adminer's auth.inc.php
 * would process it: no login runs first (a login wins over a logout there),
 * and there is no session token yet or the CSRF token is valid. A forged,
 * rejected or overridden logout keeps one-click access. \Adminer\verify_token()
 * is already loaded by bootstrap.inc.php.
 */
class YerdAdminerLogin extends \Adminer\Plugin
{
    public function __construct()
    {
        $authRuns = !empty($_POST['auth']) && (defined('YERD_TOKEN_LOGIN') || \Adminer\verify_token());
        if (!$authRuns && !empty($_POST['logout']) && (empty($_SESSION['token']) || \Adminer\verify_token())) {
            unset($_SESSION['yerd_passwordless']);
        }
        if (defined('YERD_TOKEN_LOGIN') && isset($_POST['auth']) && is_array($_POST['auth'])) {
            $auth = $_POST['auth'];
            $_SESSION['yerd_passwordless'][$auth['driver']][$auth['server']][$auth['username']] = true;
        }
    }

    public function verifyLoginToken()
    {
        return defined('YERD_TOKEN_LOGIN') ? false : null;
    }

    public function login($login, $password)
    {
        if ($password === '' && !empty($_SESSION['yerd_passwordless'][\Adminer\DRIVER][\Adminer\SERVER][$login])) {
            return true;
        }
        return null;
    }
}
