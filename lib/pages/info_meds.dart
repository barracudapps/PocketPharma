import 'package:flutter/material.dart';

import '../tools/medication.dart';
import '../auth/auth.dart';

import 'package:cached_network_image/cached_network_image.dart';

class InfoMeds extends StatefulWidget{
  const InfoMeds({Key? key, required this.auth, required this.med}) : super(key: key);

  final AuthImpl auth;
  final Medication med;

  @override
  State<InfoMeds> createState() => _InfoMedsState();
}

class _InfoMedsState extends State<InfoMeds>{

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      body: Text("SAD"),
    );
  }
  
}