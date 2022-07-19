import 'package:cloud_firestore/cloud_firestore.dart';

class Medication{
  late final String image;
  late final String name;
  late final String brand;
  late final String use;
  late final int doses;
  late int dosesLeft;
  late final List<String> symptoms;
  late final List<String> conditions;
  late final List<DateTime>? dates;
  late final List<double> price;
  late final bool prescription;
  late final String barcode;

  Medication({
    required this.image,
    required this.name,
    required this.brand,
    required this.use,
    required this.doses,
    required this.dosesLeft,
    required this.symptoms,
    required this.conditions,
    this.dates,
    required this.price,
    required this.prescription,
    required this.barcode,
  });

  String get getImage => image;
  String get getName => name;
  String get getBrand => brand;
  String get getUse => use;
  int get getDoses => doses;
  int get getDosesLeft => dosesLeft;
  List<String> get getSymptoms => symptoms;
  List<String> get getConditions => conditions;
  List<DateTime>? get getDates => dates;
  List<double> get getPrice => price;
  bool get getPrescription => prescription;
  String get getBarcode => barcode;

  set setLeft(int val) => dosesLeft = val;
}