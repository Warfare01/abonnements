package com.abonnements;

import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;

/** Affiche la notification quand l'alarme se déclenche. */
public class NotificationReceiver extends BroadcastReceiver {

    @Override
    public void onReceive(Context context, Intent intention) {
        if (intention == null) {
            return;
        }
        long id = intention.getLongExtra("id", -1);
        String titre = intention.getStringExtra("titre");
        String texte = intention.getStringExtra("texte");
        if (id < 0 || titre == null) {
            return;
        }
        Reminders.init(context);
        Reminders.notifier(context, id, titre, texte == null ? "" : texte);
        Reminders.registre(context).edit().remove(Long.toString(id)).apply();
    }
}
