package com.abonnements;

import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;

/** Remet les rappels en place après un redémarrage du téléphone ou une mise à jour. */
public class BootReceiver extends BroadcastReceiver {

    @Override
    public void onReceive(Context context, Intent intention) {
        if (intention == null || intention.getAction() == null) {
            return;
        }
        String action = intention.getAction();
        if (Intent.ACTION_BOOT_COMPLETED.equals(action)
                || "android.intent.action.QUICKBOOT_POWERON".equals(action)
                || Intent.ACTION_MY_PACKAGE_REPLACED.equals(action)) {
            Reminders.replanifierTout(context);
        }
    }
}
