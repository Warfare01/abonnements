package com.abonnements;

import android.app.Activity;
import android.app.AlarmManager;
import android.app.Notification;
import android.app.NotificationChannel;
import android.app.NotificationManager;
import android.app.PendingIntent;
import android.content.Context;
import android.content.Intent;
import android.content.SharedPreferences;
import android.content.pm.PackageManager;
import android.net.Uri;
import android.os.Build;
import android.provider.Settings;

import java.util.Map;

/**
 * Rappels : pose une alarme Android par abonnement, puis affiche la notification.
 * La liste des alarmes est aussi copiée dans les préférences : elle sert à
 * remettre les rappels en place après un redémarrage du téléphone.
 */
public final class Reminders {

    static final String EXTRA_ID = "abonnement_id";
    static final String ACTION = "com.abonnements.RAPPEL";
    static final String CHANNEL = "renouvellements";
    static final String PREFS = "rappels";
    private static final String SEPARATEUR = "\u001F";
    private static final int PERMISSION_NOTIFICATIONS = 11;

    private static Context contexte;
    private static Activity activite;
    private static String identifiantEnAttente;
    /** Hauteur des barres système, en pixels, mise à jour par Android. */
    private static int insetHaut;
    private static int insetBas;

    private Reminders() {
    }

    static void init(Context context) {
        contexte = context.getApplicationContext();
        if (context instanceof Activity) {
            activite = (Activity) context;
            installerInsets((Activity) context);
        }
        creerCanal(contexte);
    }

    /** Android transmet les barres système à cette vue : on garde leurs hauteurs. */
    private static void installerInsets(Activity activiteLocale) {
        try {
            android.view.View vue = activiteLocale.getWindow().getDecorView();
            vue.setOnApplyWindowInsetsListener((v, barres) -> {
                enregistrerInsets(barres);
                return barres;
            });
            vue.requestApplyInsets();
        } catch (Exception ignore) {
            // Sans barres système, les marges restent à zéro.
        }
    }

    private static void enregistrerInsets(android.view.WindowInsets barres) {
        try {
            if (Build.VERSION.SDK_INT >= 30) {
                android.graphics.Insets marges = barres.getInsets(
                        android.view.WindowInsets.Type.systemBars()
                                | android.view.WindowInsets.Type.displayCutout());
                insetHaut = marges.top;
                insetBas = marges.bottom;
            } else {
                insetHaut = barres.getSystemWindowInsetTop();
                insetBas = barres.getSystemWindowInsetBottom();
            }
        } catch (Exception ignore) {
            // Valeurs précédentes conservées.
        }
    }

    static void setPendingId(String id) {
        identifiantEnAttente = id;
    }

    // ------------------------------------------------------------------
    // Appelé depuis Rust (voir src/notify.rs)
    // ------------------------------------------------------------------

    public static synchronized String takePendingId() {
        String id = identifiantEnAttente;
        identifiantEnAttente = null;
        return id;
    }

    public static synchronized void schedule(long id, String titre, String texte, long quand) {
        Context contexteLocal = contexte;
        if (contexteLocal == null || quand <= System.currentTimeMillis()) {
            return;
        }
        AlarmManager gestion = (AlarmManager) contexteLocal.getSystemService(Context.ALARM_SERVICE);
        if (gestion == null) {
            return;
        }
        PendingIntent intention = intention(contexteLocal, id, titre, texte, PendingIntent.FLAG_UPDATE_CURRENT);
        if (intention == null) {
            return;
        }
        poser(gestion, quand, intention);
        registre(contexteLocal)
                .edit()
                .putString(Long.toString(id), titre + SEPARATEUR + texte + SEPARATEUR + quand)
                .apply();
    }

    public static synchronized void cancelAll() {
        Context contexteLocal = contexte;
        if (contexteLocal == null) {
            return;
        }
        AlarmManager gestion = (AlarmManager) contexteLocal.getSystemService(Context.ALARM_SERVICE);
        NotificationManager notifications =
                (NotificationManager) contexteLocal.getSystemService(Context.NOTIFICATION_SERVICE);
        SharedPreferences registre = registre(contexteLocal);
        int nombre = 0;
        for (Map.Entry<String, ?> entree : registre.getAll().entrySet()) {
            long id;
            try {
                id = Long.parseLong(entree.getKey());
            } catch (NumberFormatException ignore) {
                continue;
            }
            if (gestion != null) {
                PendingIntent intention = intention(
                        contexteLocal, id, null, null, PendingIntent.FLAG_NO_CREATE | PendingIntent.FLAG_IMMUTABLE);
                if (intention != null) {
                    gestion.cancel(intention);
                    intention.cancel();
                }
            }
            nombre += 1;
        }
        if (nombre > 0) {
            registre.edit().clear().commit();
        }
    }

    public static boolean canNotify() {
        Context contexteLocal = contexte;
        if (contexteLocal == null) {
            return false;
        }
        if (Build.VERSION.SDK_INT >= 33
                && contexteLocal.checkSelfPermission("android.permission.POST_NOTIFICATIONS")
                != PackageManager.PERMISSION_GRANTED) {
            return false;
        }
        NotificationManager notifications =
                (NotificationManager) contexteLocal.getSystemService(Context.NOTIFICATION_SERVICE);
        return notifications != null
                && (Build.VERSION.SDK_INT < 24 || notifications.areNotificationsEnabled());
    }

    public static void requestPermission() {
        Activity activiteLocale = activite;
        if (activiteLocale == null || Build.VERSION.SDK_INT < 33) {
            return;
        }
        if (activiteLocale.checkSelfPermission("android.permission.POST_NOTIFICATIONS")
                == PackageManager.PERMISSION_GRANTED) {
            return;
        }
        activiteLocale.requestPermissions(
                new String[] {"android.permission.POST_NOTIFICATIONS"}, PERMISSION_NOTIFICATIONS);
    }

    public static void openSettings() {
        Context contexteLocal = contexte;
        if (contexteLocal == null) {
            return;
        }
        Intent reglages = new Intent(Settings.ACTION_APP_NOTIFICATION_SETTINGS);
        reglages.putExtra(Settings.EXTRA_APP_PACKAGE, contexteLocal.getPackageName());
        reglages.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
        try {
            contexteLocal.startActivity(reglages);
            return;
        } catch (Exception ignore) {
            // Certains téléphones n'ont pas cet écran : on ouvre les réglages de l'application.
        }
        try {
            Intent application = new Intent(
                    Settings.ACTION_APPLICATION_DETAILS_SETTINGS,
                    Uri.parse("package:" + contexteLocal.getPackageName()));
            application.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
            contexteLocal.startActivity(application);
        } catch (Exception ignore) {
            // Rien d'autre à proposer.
        }
    }

    /**
     * Hauteur des barres système (état et navigation), en pixels : haut dans les
     * 32 bits forts, bas dans les 32 bits faibles. Un seul entier long est renvoyé :
     * aucun tableau n'est créé à chaque appel depuis Rust.
     */
    public static long insets() {
        if (insetHaut == 0 && insetBas == 0) {
            Activity activiteLocale = activite;
            if (activiteLocale != null) {
                try {
                    android.view.WindowInsets barres = activiteLocale.getWindow()
                            .getDecorView()
                            .getRootWindowInsets();
                    if (barres != null) {
                        enregistrerInsets(barres);
                    }
                    activiteLocale.getWindow().getDecorView().requestApplyInsets();
                } catch (Exception ignore) {
                    // Rien de mieux à proposer.
                }
            }
        }
        return ((long) insetHaut << 32) | (insetBas & 0xFFFFFFFFL);
    }

    // ------------------------------------------------------------------
    // Interne
    // ------------------------------------------------------------------

    private static void poser(AlarmManager gestion, long quand, PendingIntent intention) {
        try {
            if (Build.VERSION.SDK_INT >= 31 && !gestion.canScheduleExactAlarms()) {
                gestion.setAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, quand, intention);
            } else if (Build.VERSION.SDK_INT >= 23) {
                gestion.setExactAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, quand, intention);
            } else {
                gestion.setExact(AlarmManager.RTC_WAKEUP, quand, intention);
            }
        } catch (SecurityException erreur) {
            gestion.setAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, quand, intention);
        }
    }

    static SharedPreferences registre(Context context) {
        return context.getSharedPreferences(PREFS, Context.MODE_PRIVATE);
    }

    private static PendingIntent intention(
            Context context, long id, String titre, String texte, int drapeaux) {
        Intent intention = new Intent(context, NotificationReceiver.class);
        intention.setAction(ACTION);
        intention.putExtra("id", id);
        if (titre != null) {
            intention.putExtra("titre", titre);
        }
        if (texte != null) {
            intention.putExtra("texte", texte);
        }
        return PendingIntent.getBroadcast(
                context, (int) id, intention, drapeaux | PendingIntent.FLAG_IMMUTABLE);
    }

    static void creerCanal(Context context) {
        if (Build.VERSION.SDK_INT < 26) {
            return;
        }
        NotificationManager notifications =
                (NotificationManager) context.getSystemService(Context.NOTIFICATION_SERVICE);
        if (notifications == null) {
            return;
        }
        NotificationChannel canal = new NotificationChannel(
                CHANNEL, "Renouvellements", NotificationManager.IMPORTANCE_DEFAULT);
        canal.setDescription("Rappels avant le renouvellement d'un abonnement");
        notifications.createNotificationChannel(canal);
    }

    static void notifier(Context context, long id, String titre, String texte) {
        NotificationManager notifications =
                (NotificationManager) context.getSystemService(Context.NOTIFICATION_SERVICE);
        if (notifications == null) {
            return;
        }
        creerCanal(context);

        Intent ouverture = new Intent(context, MainActivity.class);
        ouverture.setFlags(Intent.FLAG_ACTIVITY_NEW_TASK
                | Intent.FLAG_ACTIVITY_SINGLE_TOP
                | Intent.FLAG_ACTIVITY_CLEAR_TOP);
        ouverture.putExtra(EXTRA_ID, Long.toString(id));
        PendingIntent contenu = PendingIntent.getActivity(
                context,
                (int) id,
                ouverture,
                PendingIntent.FLAG_UPDATE_CURRENT | PendingIntent.FLAG_IMMUTABLE);

        Notification.Builder constructeur = Build.VERSION.SDK_INT >= 26
                ? new Notification.Builder(context, CHANNEL)
                : new Notification.Builder(context);
        constructeur
                .setContentTitle(titre)
                .setContentText(texte)
                .setStyle(new Notification.BigTextStyle().bigText(texte))
                .setSmallIcon(R.drawable.ic_notification)
                .setContentIntent(contenu)
                .setCategory(Notification.CATEGORY_REMINDER)
                // Écran verrouillé : le nom et le prix de l'abonnement restent cachés.
                .setVisibility(Notification.VISIBILITY_PRIVATE)
                .setAutoCancel(true);
        if (Build.VERSION.SDK_INT < 26) {
            constructeur.setPriority(Notification.PRIORITY_DEFAULT);
        }
        try {
            notifications.notify((int) id, constructeur.build());
        } catch (SecurityException ignore) {
            // Notifications bloquées : l'écran des rappels le signale.
        }
    }

    /** Après un redémarrage : toutes les alarmes sont reposées depuis les préférences. */
    static void replanifierTout(Context context) {
        init(context);
        for (Map.Entry<String, ?> entree : registre(context).getAll().entrySet()) {
            long id;
            try {
                id = Long.parseLong(entree.getKey());
            } catch (NumberFormatException ignore) {
                continue;
            }
            Object valeur = entree.getValue();
            if (!(valeur instanceof String)) {
                continue;
            }
            String[] morceaux = ((String) valeur).split(SEPARATEUR, 3);
            if (morceaux.length < 3) {
                continue;
            }
            try {
                schedule(id, morceaux[0], morceaux[1], Long.parseLong(morceaux[2]));
            } catch (NumberFormatException ignore) {
                // Entrée illisible : on l'ignore.
            }
        }
    }
}
