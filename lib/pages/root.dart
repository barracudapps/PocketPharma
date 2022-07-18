import 'package:flutter/material.dart';

import 'home.dart';
import 'login.dart';
import '../auth/auth.dart';
import '../tools/global_variables.dart' as GV;

class RootPage extends StatefulWidget {
  RootPage(this.auth);

  final AuthImpl auth;

  @override
  State<StatefulWidget> createState() => _RootPageState();
}

enum AuthStatus {
  NOT_DETERMINED,
  NOT_SIGNED_IN,
  SIGNED_IN,
}

class _RootPageState extends State<RootPage> {
  AuthStatus authStatus = AuthStatus.NOT_DETERMINED;
  String? _userID = "";

  @override
  void initState(){
    super.initState();
    widget.auth.getCurrentUser().then((user) {
      setState(() {
        _userID ??= user?.uid;
        authStatus = user?.uid == null ? authStatus = AuthStatus.NOT_SIGNED_IN:AuthStatus.SIGNED_IN;
      });
    });
  }

  void _signedIn() {
    widget.auth.getCurrentUser().then((user) {
      setState(() {
        _userID = user?.uid.toString();
      });
    });
    setState(() => authStatus = AuthStatus.SIGNED_IN);
  }

  void _signedOut() {
    setState(() {
      authStatus = AuthStatus.NOT_SIGNED_IN;
      _userID = "";
    });
  }

  Widget _buildWaitingScreen() => Scaffold(
    body: Container(
      height: 20.0,
      width: 20.0,
      alignment: Alignment.center,
      child: const CircularProgressIndicator(),
    ),
  );

  @override
  Widget build(BuildContext context) {
    GV.globalH = MediaQuery.of(context).size.height;
    GV.globalW = MediaQuery.of(context).size.width;

    switch (authStatus) {
      case AuthStatus.NOT_SIGNED_IN:
        return LoginPage(
          auth: widget.auth,
          onSignedIn: _signedIn,
        );
      case AuthStatus.SIGNED_IN:
        widget.auth.getCurrentUserID().then((value) => _userID = value);
        print("HERE= "+_userID.toString());
        if(_userID != null && _userID!.isNotEmpty) {
          return HomePage(
            userID: _userID,
            auth: widget.auth,
            onSignedOut: _signedOut,
          );
        }
        return LoginPage(
          auth: widget.auth,
          onSignedIn: _signedIn,
        );
        break;
      case AuthStatus.NOT_DETERMINED:
        return _buildWaitingScreen();
    }
    return _buildWaitingScreen();
  }
}