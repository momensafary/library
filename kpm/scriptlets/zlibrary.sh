#!/bin/sh
# Name: ZLibrary
# Keep launcher alive while KPM activates the WAF.
setsid sh -c 'exec /var/local/kmc/bin/kpm launch zlibrary' </dev/null >/dev/null 2>&1 &
wait $! || exit $?
_i=0
while [ "$_i" -lt 15 ]; do
 [ "$(lipc-get-prop com.lab126.appmgrd activeApp 2>/dev/null)" = "org.elinova.zlibrary" ] && break
 sleep 1; _i=$((_i+1))
done
