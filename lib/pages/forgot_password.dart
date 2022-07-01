import 'package:flutter/material.dart';

import '../auth/auth.dart';
import '../tools/global_variables.dart' as GV;

class ForgotPasswordPage extends StatefulWidget {
  const ForgotPasswordPage({required this.auth});

  final AuthImpl auth;

  @override
  State<StatefulWidget> createState() => _ForgotPasswordState();
}

class _ForgotPasswordState extends State<ForgotPasswordPage> {
  final formKey = GlobalKey<FormState>();
  late String _email;

  bool validateAndSave() {
    final form = formKey.currentState;
    if (form!.validate()) {
      form.save();
      return true;
    }
    return false;
  }

  void validateAndSubmit() async {
    if (validateAndSave()) {
      try {
        await widget.auth.resetPassword(_email);
      } catch (e) {
        print('Error: $e');
      }
    }
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      resizeToAvoidBottomInset: false,
      body: Stack(
        children: <Widget>[
          Container(
            width: GV.globalW,
            height: GV.globalH,
            decoration: const BoxDecoration(color: Colors.green),
          ),
          Row(
            mainAxisAlignment: MainAxisAlignment.spaceEvenly,
            children: [
              SizedBox(width: GV.globalW/4,),
              Flexible(
                child: Form(
                  key: formKey,
                  child: Column(
                    mainAxisAlignment: MainAxisAlignment.center,
                    crossAxisAlignment: CrossAxisAlignment.center,
                    children: <Widget>[
                      const SizedBox(height: 15.0),
                      _emailInput(),
                      const SizedBox(height: 15.0),
                      _submitButton(),
                      _backButton(),
                    ],
                  ),
                ),
              ),
              SizedBox(width: GV.globalW/4,),
            ],
          ),
        ],
      ),
    );
  }

  Widget _emailInput() =>
      TextFormField(
        keyboardType: TextInputType.emailAddress,
        style: const TextStyle(color: Colors.white),
        maxLength: 60,
        maxLines: 1,
        autofocus: false,
        decoration: const InputDecoration(
            enabledBorder: UnderlineInputBorder(
              borderSide: BorderSide(color: Colors.white),
            ),
            hintText: "e-mail",
            hintStyle: TextStyle(color: Colors.white),
            icon: Icon(
              Icons.mail,
              color: Colors.white,
            )),
        validator: (value) => value!.isEmpty ? "Mail vide" : null,
        onSaved: (value) => _email = value!,
      );

  Widget _backButton() =>
      TextButton(
      child: const Text("Retour",
          style: TextStyle(fontSize: 18.0, fontWeight: FontWeight.w600, color: Colors.white)),
      onPressed: () => Navigator.of(context).pop(),
    );

  Widget _submitButton() => Padding(
    padding: const EdgeInsets.symmetric(vertical: 0.0),
    child: Material(
      borderRadius: BorderRadius.circular(30.0),
      shadowColor: Colors.redAccent.shade100,
      elevation: 1.0,
      child: MaterialButton(
        minWidth: 290.0,
        height: 35.0,
        color: Colors.green,
        child: const Text("Réinitialliser",
            style: TextStyle(fontSize: 20.0, color: Colors.white70)),
        onPressed: validateAndSubmit,
      ),
    ),
  );
}