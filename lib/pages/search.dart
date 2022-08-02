import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter/foundation.dart';
import 'dart:async';

import '../tools/medication.dart';
import '../tools/medslist.dart';
import '../auth/auth.dart';
import 'home.dart';

import 'package:searchable_listview/searchable_listview.dart';
import 'package:barcode_scan2/barcode_scan2.dart';
import 'package:cached_network_image/cached_network_image.dart';


class MedPage extends StatefulWidget{
  const MedPage({Key? key, required this.auth, required this.perso}) : super(key: key);

  final AuthImpl? auth;
  final bool perso;

  @override
  State<MedPage> createState() => _MedPageState();
}

class _MedPageState extends State<MedPage>{
  late List<Medication> utilList;
  late String barcode;

  List<Medication> _filterMedList(String searchTerm) =>
      utilList.where((element) =>
      element.getName.toLowerCase().contains(searchTerm) ||
          element.getBrand.toLowerCase().contains(searchTerm),
      ).toList();

  Future scan() async {
    bool _found = false;
    bool _end = false;

    try {
      ScanResult scresult = await BarcodeScanner.scan();
      String bcode = scresult.rawContent;
      setState(() => barcode = bcode);
      while(!_end){
        for(Medication med in utilList) {
          if (med.barcode != "") {
            List<String> _cd = med.barcode.split("/");
            for (String _every in _cd) {
              List<String> _splitted = _every.split("");
              if (listEquals(_splitted, barcode.split("").sublist(1))) {
                _found = true;
                _showDialog(med);
                _end = true;
              }
            }
          }
        }
        _end = true;
      };
      if(!_found) {
        _showUnfoundDialog();
      }
    } on PlatformException catch (e) {
      if (e.code == BarcodeScanner.cameraAccessDenied) {
        setState(() {
          barcode = 'The user did not grant the camera permission!';
        });
      } else {
        setState(() => barcode = 'Unknown error: $e');
      }
    } on FormatException{
      setState(() => barcode = 'null (User returned using the "back"-button before scanning anything. Result)');
    } catch (e) {
      setState(() => barcode = 'Unknown error: $e');
    }
  }

  void _showUnfoundDialog() => showDialog(
    context: context,
    builder: (BuildContext context){
      return AlertDialog(
        shape: RoundedRectangleBorder(
            borderRadius: BorderRadius.circular(25.0)),
        title: const Text("Introuvable"),
        content: const Text("Le code scanné ne correspond à aucun médicament repris dans notre base de données."),
        actions: <Widget>[
          ElevatedButton(
            onPressed: () => Navigator.of(context).pop(),
            style: ButtonStyle(
              padding: MaterialStateProperty.all(const EdgeInsets.symmetric(vertical: 10, horizontal: 12)),
              shape: MaterialStateProperty.all(
                RoundedRectangleBorder(
                  borderRadius: BorderRadius.circular(25.0),
                ),
              ),
            ),
            child: const Text("OK !",
              style: TextStyle(fontSize: 15.0, color: Colors.white70),),
          ),
        ],
      );
    },
  );

  _showDialog(Medication med) => showDialog(
    context: context,
    builder: (BuildContext context) => AlertDialog(
      shape: RoundedRectangleBorder(
          borderRadius: BorderRadius.circular(25.0)),
      title: const Text("Trouvé !"),
      content: MedItem(medication: med),
      actions: <Widget>[
        ElevatedButton(
          onPressed: () => Navigator.of(context).pop(),
          style: ButtonStyle(
            padding: MaterialStateProperty.all(const EdgeInsets.symmetric(vertical: 10, horizontal: 12)),
            shape: MaterialStateProperty.all(
              RoundedRectangleBorder(
                borderRadius: BorderRadius.circular(25.0),
              ),
            ),
          ),
          child: const Text("N'oublie pas de lire la notice !"),
        ),
      ],
    ),
  );

  _showDetails(Medication med) => showDialog(
    context: context,
    builder: (BuildContext context) => AlertDialog(
      shape: RoundedRectangleBorder(
          borderRadius: BorderRadius.circular(25.0)),
      content: MedItem(medication: med),
      actions: <Widget>[
        ElevatedButton(
          onPressed: () => Navigator.of(context).pop(),
          style: ButtonStyle(
            padding: MaterialStateProperty.all(const EdgeInsets.symmetric(vertical: 10, horizontal: 12)),
            shape: MaterialStateProperty.all(
              RoundedRectangleBorder(
                borderRadius: BorderRadius.circular(25.0),
              ),
            ),
          ),
          child: const Text("N'oublie pas de lire la notice !"),
        ),
      ],
    ),
  );

  @override
  Widget build(BuildContext context) {
    utilList = widget.perso == true? myMedsList: medsList;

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
      body: SizedBox(
        width: double.infinity,
        child: Column(
          children: [
            Expanded(
              child: Padding(
                padding: const EdgeInsets.all(15),
                child: SearchableList<Medication>(
                  sliverScrollEffect: true,
                  initialList: utilList,
                  builder: (Medication med) => MedItem(medication: med),
                  filter: _filterMedList,
                  emptyWidget: const EmptyView(),
                  onItemSelected: (Medication med) {
                    widget.auth!.setHistory(med);
                    _showDetails(med);
                  },
                  inputDecoration: InputDecoration(
                    labelText: "Search medication",
                    fillColor: Colors.white,
                    focusedBorder: OutlineInputBorder(
                      borderSide: const BorderSide(
                        color: Colors.blue,
                        width: 1.0,
                      ),
                      borderRadius: BorderRadius.circular(10.0),
                    ),
                  ),
                ),
              ),
            ),
          ],
        ),
      ),
      floatingActionButton: widget.perso == true ? FloatingActionButton(
        backgroundColor: Theme.of(context).primaryColor,
        onPressed: () => scan(),
        tooltip: 'Ajouter',
        child: const Icon(Icons.add),
      ): null,
    );
  }
}

class EmptyView extends StatelessWidget {
  const EmptyView({Key? key}) : super(key: key);

  @override
  Widget build(BuildContext context) {
    return Column(
      mainAxisAlignment: MainAxisAlignment.center,
      children: const [
        Icon(
          Icons.error_outline,
          color: Colors.red,
        ),
        Text('Aucun médicament trouvé'),
      ],
    );
  }
}

class MedItem extends StatelessWidget {
  final Medication medication;

  const MedItem({
    Key? key,
    required this.medication,
  }) : super(key: key);

  @override
  Widget build(BuildContext context) {
    return Padding(
      padding: const EdgeInsets.all(8.0),
      child: Container(
        height: 60,
        decoration: BoxDecoration(
          color: Colors.black,
          borderRadius: BorderRadius.circular(10),
        ),
        child: Row(
          mainAxisAlignment: MainAxisAlignment.spaceBetween,
          children: [
            Row(
              children: [
                SizedBox(
                  height: 60,
                  width: 60,
                  child: Material(
                    borderRadius: const BorderRadius.horizontal(left: Radius.circular(5)),
                    child: CachedNetworkImage(
                      imageUrl: medication.getImage,
                      fit: BoxFit.cover,
                    ),//AssetImage("assets/images/${medication.getImage}.webp"),
                  ),
                ),
                const SizedBox(
                  width: 10,
                ),
                Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  mainAxisAlignment: MainAxisAlignment.center,
                  children: [
                    Text(
                      medication.getName,
                      style: const TextStyle(
                        color: Colors.white,
                        fontWeight: FontWeight.bold,
                      ),
                    ),
                    Text(
                      medication.getBrand,
                      style: const TextStyle(
                        color: Colors.white,
                        fontWeight: FontWeight.bold,
                      ),
                    ),
                    Text(
                      "Min. price: ${medication.getPrice.first}€",
                      style: const TextStyle(
                        color: Colors.white,
                      ),
                    ),
                  ],
                ),
              ],
            ),
            Container(
              padding: const EdgeInsets.only(right: 10),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.end,
                mainAxisAlignment: MainAxisAlignment.center,
                children: [
                  Text(medication.getDoses.toString()),
                ],
              ),
            ),
          ],
        ),
      ),
    );
  }
}