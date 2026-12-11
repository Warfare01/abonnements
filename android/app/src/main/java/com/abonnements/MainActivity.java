package com.abonnements;

import android.app.NativeActivity;
import android.content.Intent;
import android.os.Bundle;

/**
 * Activité principale : elle héberge l'interface dessinée en Rust
 * et transmet à l'application l'abonnement ouvert depuis une notification.
 */
public class MainActivity extends NativeActivity {

    @Override
    protected void onCreate(Bundle etat) {
        Reminders.init(this);
        lireIntention(getIntent());
        super.onCreate(etat);
    }

    @Override
    protected void onNewIntent(Intent intention) {
        super.onNewIntent(intention);
        setIntent(intention);
        lireIntention(intention);
    }

    @Override
    protected void onResume() {
        super.onResume();
        Reminders.init(this);
    }

    private void lireIntention(Intent intention) {
        if (intention == null) {
            return;
        }
        String id = intention.getStringExtra(Reminders.EXTRA_ID);
        if (id != null) {
            Reminders.setPendingId(id);
            intention.removeExtra(Reminders.EXTRA_ID);
        }
    }
}
