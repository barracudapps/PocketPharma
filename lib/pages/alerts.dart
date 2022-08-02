import 'package:flutter/material.dart';

import '../auth/auth.dart';
import 'home.dart';

class AlertPage extends StatefulWidget{
  const AlertPage({required this.auth});

  final AuthImpl auth;

  @override
  State<StatefulWidget> createState() => AlertState();
}

class AlertState extends State<AlertPage>{
  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(
        actions: [
          MaterialButton(
            child: const Icon(Icons.close),
            onPressed: () => Navigator.pushReplacement(
              context,
              MaterialPageRoute(
                builder: (context) => HomePage(auth: Auth()),
              ),
            ),
          ),
        ],
      ),
    );
  }
}