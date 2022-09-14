import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:pocket_pharma/pages/info_meds.dart';

import 'pages/root.dart';
import 'auth/auth.dart';
import 'pages/info_meds.dart';

import 'package:firebase_core/firebase_core.dart';
import 'package:easy_localization/easy_localization.dart';

void main() {
  WidgetsFlutterBinding.ensureInitialized();
  Firebase.initializeApp();
  SystemChrome.setEnabledSystemUIMode(SystemUiMode.manual, overlays: []);
  SystemChrome.setPreferredOrientations([DeviceOrientation.portraitUp, DeviceOrientation.portraitDown])
      .then((_) => EasyLocalization.ensureInitialized()
      .then((_) => runApp(EasyLocalization(
      child: const MyApp(),
      useOnlyLangCode: true,
      fallbackLocale: const Locale('fr', null),
      supportedLocales: const [
        Locale('fr', null),
      ],
      path: 'assets/locale'))));
}
class MyApp extends StatelessWidget {
  const MyApp({Key? key}) : super(key: key);

  @override
  Widget build(BuildContext context) {
    return MaterialApp(
      builder: (context, widget) {
        Widget error = const Text("Oups ! Il y a eu un petit souci...\nRelancez l'application");
        if (widget is Scaffold || widget is Navigator) {
          error = Scaffold(body: Center(child: error));
        }
        ErrorWidget.builder = (errorDetails) => error;
        if (widget != null) return widget;
        throw ('widget is null');
      },
      title: 'Pocket Pharma',
      theme: ThemeData(
        primaryColor: Colors.lightGreen,
        brightness: Brightness.dark,
      ),
      debugShowCheckedModeBanner: false,
      localizationsDelegates: context.localizationDelegates,
      supportedLocales: context.supportedLocales,
      locale: context.locale,
      home: RootPage(Auth()),//HomePage(auth: Auth()),
    );
  }
}