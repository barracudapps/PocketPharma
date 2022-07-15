import 'package:flutter/material.dart';
import 'package:pocket_pharma/auth/auth.dart';
import 'package:pocket_pharma/pages/root.dart';
import 'package:pocket_pharma/tools/medication.dart';

import '../tools/global_variables.dart' as GV;
import '../tools/medslist.dart';
import 'alerts.dart';
import 'search.dart';

import 'package:font_awesome_flutter/font_awesome_flutter.dart';
import 'package:draggable_home/draggable_home.dart';

class HomePage extends StatefulWidget {
  const HomePage({Key? key, this.userID, this.auth, this.onSignedOut}) : super(key: key);

  final String? userID;
  final AuthImpl? auth;
  final VoidCallback? onSignedOut;

  @override
  State<HomePage> createState() => _HomePageState();
}

class _HomePageState extends State<HomePage> {
  late List<Medication> _pvMeds;

  ListView _myListView() => ListView.builder(
    padding: const EdgeInsets.only(top: 0),
    scrollDirection: Axis.horizontal,
    physics: const BouncingScrollPhysics(),
    shrinkWrap: true,
    itemCount: 10,
    itemBuilder: (context, index) {
      return Row(
        children: [
          IconButton(
            onPressed: () => null,
            icon: const Icon(
              FontAwesomeIcons.hourglass,
              color: Colors.white,
              size: 50,
            ),
          ),
          const SizedBox(width: 10,),
        ],
      );
    },
  );

  void _getMeds() async{
    _pvMeds = await widget.auth!.getMeds();
  }

  @override
  Widget build(BuildContext context) {
    _getMeds();

    return DraggableHome(
      alwaysShowLeadingAndAction: true,
      title: const Text("Pocket Pharma"),
      leading: IconButton(
        onPressed: () {
          Auth().signOut();
          Navigator.pushReplacement(
            context,
            MaterialPageRoute(
              builder: (context) =>  RootPage(widget.auth!),
            ),
          );
        },
        icon: const Icon(
          Icons.exit_to_app,
        ),
      ),
      actions: [
        IconButton(
          onPressed: () => null,
          icon: const Icon(
            Icons.settings,
            color: Colors.white,
          ),
        ),
      ],
      headerWidget: Container (
        decoration: const BoxDecoration(
          image: DecorationImage(
            image: AssetImage("assets/images/medocs.jpg"),
            fit: BoxFit.cover,
            opacity: 0.5,
            colorFilter: ColorFilter.mode(
              Colors.black,
              BlendMode.dstATop,
            ),
          ),
        ),
        child: Column(
          children: [
            const SizedBox(height: 40,),
            const Center(
              child: Text(
                "Pocket Pharma",
                style: TextStyle(
                  fontSize: 30,
                  fontWeight: FontWeight.bold,
                ),
              ),
            ),
            const SizedBox(height: 40,),
            Row(
              mainAxisAlignment: MainAxisAlignment.spaceBetween,
              children: [
                Container(
                  padding: const EdgeInsets.only(left: 15),
                  child: const Text(
                    "Récent",
                    style: TextStyle(
                      color: Colors.white,
                      fontSize: 20,
                      fontWeight: FontWeight.bold,
                    ),
                  ),
                ),
                Container(
                  padding: const EdgeInsets.only(right: 15),
                  child: Text("Effacer",
                    style: TextStyle(
                      decoration: TextDecoration.underline,
                      color: Theme.of(context).primaryColor,
                      fontSize: 15,
                      fontWeight: FontWeight.bold,
                    ),
                  ),
                ),
              ],
            ),
            const SizedBox(height: 40,),
            Container(
              height: 60,
              padding: const EdgeInsets.symmetric(horizontal: 10),
              child: _myListView(),
            ),
          ],
        ),
      ),
      body: [
        Card(
          child: ListTile(
            leading: Icon(
              Icons.medication_outlined,
              color: Theme.of(context).primaryColor,
            ),
            title: Text(
              "Ma pharmacie",
              style: TextStyle(
                color: Theme.of(context).primaryColor,
              ),
            ),
            trailing: SizedBox(
              width: MediaQuery.of(context).size.width/7,
              child: Row(
                children: [
                  Text(
                    medsList.length.toString(),
                    style: TextStyle(
                      color: Theme.of(context).primaryColor,
                    ),
                  ),
                  const SizedBox(width: 10,),
                  Icon(
                    FontAwesomeIcons.anglesRight,
                    color: Theme.of(context).primaryColor,
                  ),
                ],
                mainAxisSize: MainAxisSize.max,
                mainAxisAlignment: MainAxisAlignment.end,
              ),
            ),
            onTap: () => Navigator.pushReplacement(
              context,
              MaterialPageRoute(
                builder: (context) => const MedPage(),
              ),
            ),
          ),
        ),
        Card(
          child: ListTile(
            leading: Icon(
              Icons.medication_outlined,
              color: Theme.of(context).primaryColor,
            ),
            title: Text(
              "Tous les médicaments",
              style: TextStyle(
                color: Theme.of(context).primaryColor,
              ),
            ),
            trailing: SizedBox(
              width: MediaQuery.of(context).size.width/7,
              child: Row(
                children: [
                  Text(
                    medsList.length.toString(),
                    style: TextStyle(
                      color: Theme.of(context).primaryColor,
                    ),
                  ),
                  const SizedBox(width: 10,),
                  Icon(
                    FontAwesomeIcons.anglesRight,
                    color: Theme.of(context).primaryColor,
                  ),
                ],
                mainAxisSize: MainAxisSize.max,
                mainAxisAlignment: MainAxisAlignment.end,
              ),
            ),
            onTap: () => null, /*Navigator.pushReplacement(
              context,
              MaterialPageRoute(
                builder: (context) => null,
              ),
            ),*/
          ),
        ),
        Card(
          child: ListTile(
            leading: const Icon(
              Icons.warning_amber_rounded,
              color: Colors.deepOrangeAccent,
            ),
            title: const Text(
              "Alertes",
              style: TextStyle(
                color: Colors.deepOrangeAccent,
              ),
            ),
            trailing: const Icon(
              FontAwesomeIcons.anglesRight,
              color: Colors.deepOrangeAccent,
            ),
            onTap: () => Navigator.push(
              context,
              MaterialPageRoute(
                builder: (context) => AlertPage(auth: widget.auth!),
              ),
            ),
          ),
        ),
      ],
    );
  }
}
