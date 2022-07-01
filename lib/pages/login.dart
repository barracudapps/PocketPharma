import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

import '../auth/auth.dart';
import '../pages/forgot_password.dart';
import '../tools/global_variables.dart' as GV;

import 'package:url_launcher/url_launcher.dart';
import 'package:font_awesome_flutter/font_awesome_flutter.dart';


class LoginPage extends StatefulWidget {
  LoginPage({required this.auth, required this.onSignedIn});

  final AuthImpl auth;
  final VoidCallback onSignedIn;

  @override
  State<StatefulWidget> createState() => _LoginPageState();
}

enum FormMode { SIGNIN, SIGNUP }

class _LoginPageState extends State<LoginPage> {
  final formKey = GlobalKey<FormState>();

  late bool _isLoading;
  bool _alpha = false;
  bool _obscureText = true;

  late String _email;
  late String _password;
  FormMode _formMode = FormMode.SIGNIN;
  late bool _checkBox;

  @override
  void initState(){
    _checkBox = false;
    _isLoading = false;
    super.initState();
  }

  Widget _showCircularProgress() =>
      _isLoading? const Center(child: CircularProgressIndicator()): const SizedBox(height: 0.0, width: 0.0,);

  bool validateAndSave() {
    final form = formKey.currentState;
    if (form!.validate()) {
      form.save();
      return true;
    }
    return false;
  }

  void validateAndSubmit()async{
    setState(() {
      _isLoading = true;
    });
    if(validateAndSave()) {
      String? userId = '';
      try {
        if(_formMode == FormMode.SIGNIN) {
          userId = await widget.auth.signIn(_email, _password);
          _alpha = true;
        } else {
          if(_checkBox) {
            userId = await widget.auth.signUp(_email, _password);
            _showDialog2();
            setState(() {
              _formMode = FormMode.SIGNIN;
              _isLoading = false;
            });
          }else {
            _alpha = false;
            showDialog(
              context: context,
              builder: (BuildContext context) {
                return AlertDialog(
                  shape: RoundedRectangleBorder(
                      borderRadius: BorderRadius.circular(25.0)),
                  title: const Text("Conditions Générales d'Utilisation"),
                  content: const Text("Veuillez lire les conditions générales d'utilisation."),
                  actions: <Widget>[
                    ElevatedButton(
                      onPressed: () => Navigator.of(context).pop(),
                      style: ButtonStyle(
                        padding: MaterialStateProperty.all(
                          const EdgeInsets.symmetric(
                            vertical: 10.0,
                            horizontal: 12.0,
                          ),
                        ),
                        shape: MaterialStateProperty.all(
                          RoundedRectangleBorder(
                            borderRadius: BorderRadius.circular(25.0),
                          ),
                        ),
                      ),
                      child: const Text("Les quoi ?",
                        style: TextStyle(
                            fontSize: 15.0, color: Colors.white70),),
                    )
                  ],
                );
              },
            );
          }
        }
        setState(() {
          _isLoading = false;
        });
        if(userId.isNotEmpty && _alpha) {
          widget.onSignedIn();
        }
      } catch (e) {
        setState(() {
          print(e);
          _isLoading = false;
          if(userId == null) {
            showDialog(
              context: context,
              builder: (BuildContext context){
                return AlertDialog(
                  shape: RoundedRectangleBorder(
                      borderRadius: BorderRadius.circular(25.0)),
                  title: const Text("E-mail"),
                  content: const Text("L'adresse mail n'a pas été vérifiée"),
                  actions: <Widget>[
                    ElevatedButton(
                      onPressed: () => Navigator.of(context).pop(),
                      style: ButtonStyle(
                        padding: MaterialStateProperty.all(
                          const EdgeInsets.symmetric(
                            vertical: 10.0,
                            horizontal: 12.0,
                          ),
                        ),
                        shape: MaterialStateProperty.all(
                          RoundedRectangleBorder(
                            borderRadius: BorderRadius.circular(25.0),
                          ),
                        ),
                      ),
                      child: const Text("Oups !",
                        style: TextStyle(fontSize: 15.0, color: Colors.white70),),
                    )
                  ],
                );
              },
            );
          }else {
            _showDialog();
          }
        });
      }
    }
  }

  void validateAndSubmitGoogleSignIn() async {
    try {
      await widget.auth.googleSignIn();
      widget.onSignedIn();
    } catch (e) {
      _showDialog();
    }
  }

  void _signUp() {
    formKey.currentState!.reset();
    setState(() {
      _formMode = FormMode.SIGNUP;
    });
  }

  void _signIn() {
    formKey.currentState!.reset();
    setState(() {
      _formMode = FormMode.SIGNIN;
    });
  }

  void _showDialog(){
    showDialog(
        context: context,
        builder: (BuildContext context){
          return AlertDialog(
            shape: RoundedRectangleBorder(
                borderRadius: BorderRadius.circular(25.0)),
            title: const Text("Problème"),
            content: const Text("Problème 2"),
            actions: <Widget>[
              ElevatedButton(
                onPressed: () => Navigator.of(context).pop(),
                style: ButtonStyle(
                  padding: MaterialStateProperty.all(
                    const EdgeInsets.symmetric(
                      vertical: 10.0,
                      horizontal: 12.0,
                    ),
                  ),
                  shape: MaterialStateProperty.all(
                    RoundedRectangleBorder(
                      borderRadius: BorderRadius.circular(25.0),
                    ),
                  ),
                ),
                child: const Text("OK",
                  style: TextStyle(fontSize: 15.0, color: Colors.white),),
              ),
            ],
          );
        }
    );
  }

  void _showDialog2(){
    showDialog(
      context: context,
      builder: (BuildContext context){
        return AlertDialog(
          shape: RoundedRectangleBorder(
              borderRadius: BorderRadius.circular(25.0)),
          title: const Text("Bienvenue"),
          content: const Text("Message de bienvenue"),
          actions: <Widget>[
            ElevatedButton(
              onPressed: () => Navigator.of(context).pop(),
              style: ButtonStyle(
                padding: MaterialStateProperty.all(
                  const EdgeInsets.symmetric(
                    vertical: 10.0,
                    horizontal: 12.0,
                  ),
                ),
                shape: MaterialStateProperty.all(
                  RoundedRectangleBorder(
                    borderRadius: BorderRadius.circular(25.0),
                  ),
                ),
              ),
              child: const Text("C'est parti !", style: TextStyle(fontSize: 15.0, color: Colors.white70),),
            )
          ],
        );
      },
    );
  }

  Widget _logo(String path, double radius, String tag) =>
      Hero(
        tag: tag,
        child: CircleAvatar(
          backgroundColor: Colors.transparent,
          radius: radius,
          child: Image.asset(path),
        ),
      );

  Widget _checkboxCGU() => _formMode == FormMode.SIGNUP?
      Row(
        children: <Widget>[
          InkWell(
            onTap: () {
              setState(() {
                _checkBox = !_checkBox;
              });
            },
            child: Padding(
              padding: const EdgeInsets.all(10.0),
              child: _checkBox
                  ? const Icon(Icons.check_circle, size: 22.0, color: Colors.blue,)
                  : const Icon(FontAwesomeIcons.circle, size: 22.0, color: Colors.blue,),
            ),
          ),
          GestureDetector(
            onTap: () => launchUrl(Uri.https("https://www.barracudapps.com/applis/pocketpharma.php","")),
            child: const Text("Conditions Générales",
              style: TextStyle(fontSize: 13.0,
                color: Colors.blue,
                decoration: TextDecoration.underline,
              ),
            ),
          )
        ],
      ): const SizedBox(height: 17,);

  Widget _emailInput() =>
      Padding(
        padding: const EdgeInsets.fromLTRB(0.0, 15.0, 0.0, 0.0),
        child:TextFormField(
          style: const TextStyle(color: Colors.greenAccent),
          keyboardType: TextInputType.emailAddress,
          maxLength: 60,
          autofocus: false,
          decoration: const InputDecoration(
            enabledBorder: UnderlineInputBorder(
              borderSide: BorderSide(color: Colors.greenAccent),
            ),
            hintText: "e-mail",
            hintStyle: TextStyle(color: Colors.greenAccent),
            icon: Icon(
              Icons.mail,
              color: Colors.greenAccent,
            ),
          ),
          validator: (value) =>
          value!.isEmpty ? "e-mail vide" : null,
          onSaved: (value) => _email = value!,
        ),
      );

  Widget _passwordInput() =>
      Padding(
        padding: const EdgeInsets.fromLTRB(0.0, 5.0, 0.0, 0.0),
        child: Row(
          mainAxisSize: MainAxisSize.max,
          children: <Widget>[
            SizedBox(
              width: GV.globalW - 124,
              child: TextFormField(
                style: const TextStyle(color: Colors.greenAccent),
                obscureText: _obscureText,
                autofocus: false,
                decoration: const InputDecoration(
                  enabledBorder: UnderlineInputBorder(
                    borderSide: BorderSide(color: Colors.greenAccent),
                  ),
                  hintText: "Mot de passe",
                  hintStyle: TextStyle(color: Colors.greenAccent),
                  icon: Icon(
                    Icons.lock,
                    color: Colors.greenAccent,
                  ),
                ),
                validator: (value) =>
                value!.isEmpty ? "Mot de passe vide" : null,
                onSaved: (value) => _password = value!,
              ),
            ),
            TextButton(
              onPressed: () =>
                  setState(() {
                    _obscureText = !_obscureText;
                  }),
              child: Icon(
                _obscureText ? FontAwesomeIcons.solidEye : FontAwesomeIcons
                    .solidEyeSlash, color: Colors.greenAccent,),
            ),
          ],
        ),
      );

  Widget _forgotPassword() =>
      GestureDetector(
        onTap: () =>
          Navigator.of(context).push(
          MaterialPageRoute(
            builder: (context) => ForgotPasswordPage(auth: widget.auth),
          ),
        ),
        child: const Text(
          "Mot de passe oublié",
          style: TextStyle(fontSize: 13.0, color: Colors.blue, decoration: TextDecoration.underline),
        ),
      );

  Widget _label() =>
      TextButton(
        child: _formMode == FormMode.SIGNIN
            ? const Text("Créer un compte",
            style: TextStyle(fontSize: 18.0, fontWeight: FontWeight.w600, color: Colors.greenAccent))
            : const Text("Se connecter",
            style: TextStyle(fontSize: 18.0, fontWeight: FontWeight.w600, color: Colors.greenAccent)),
        onPressed: _formMode == FormMode.SIGNIN
            ? _signUp
            : _signIn,
      );

  Widget _submitButton() =>
      _formMode == FormMode.SIGNIN
        ? Padding(
        padding: const EdgeInsets.symmetric(vertical: 0.0),
        child: Material(
          borderRadius: BorderRadius.circular(30.0),
          shadowColor: Colors.redAccent.shade100,
          elevation: 1.0,
          child: MaterialButton(
            minWidth: 290.0,
            height: 35.0,
            color: Colors.green,
            child: const Text("Connexion",
              style: TextStyle(fontSize: 20.0, color: Colors.white),),
            onPressed: validateAndSubmit,
          ),
        ),
      )
        : Padding(
        padding: const EdgeInsets.symmetric(vertical: 0.0),
        child: Material(
          borderRadius: BorderRadius.circular(30.0),
          shadowColor: Colors.redAccent.shade100,
          elevation: 1.0,
          child: MaterialButton(
            minWidth: 290.0,
            height: 35.0,
            color: Colors.green,
            child: const Text("Créer un compte",
              style: TextStyle(fontSize: 20.0, color: Colors.white),),
            onPressed: validateAndSubmit,
          ),
        ),
      );

  Widget _googleSignIn() =>
      Padding(
        padding: const EdgeInsets.symmetric(vertical: 8.0),
        child: ElevatedButton(
          style: ButtonStyle(
            backgroundColor: MaterialStateProperty.all(Colors.transparent),
            elevation: MaterialStateProperty.all(0),
          ),
          child:_logo("assets/images/google.png", 20, 'google'),
          onPressed: validateAndSubmitGoogleSignIn,
        ),
      );

  Widget _body() =>
      Form(
        key: formKey,
        child: Container(
          margin: const EdgeInsets.all(30),
          child: Column(
            mainAxisAlignment: MainAxisAlignment.center,
            crossAxisAlignment: CrossAxisAlignment.center,
            children: <Widget>[
              _emailInput(),
              _passwordInput(),
              SizedBox(height: GV.globalH/35,),
              Row(
                mainAxisAlignment: MainAxisAlignment.spaceBetween,
                crossAxisAlignment: CrossAxisAlignment.end,
                children: <Widget>[
                  _formMode == FormMode.SIGNUP? _checkboxCGU():_forgotPassword(),
                ],
              ),
              SizedBox(height: GV.globalH/35,),
              _submitButton(),
              _label(),
              Row(
                mainAxisAlignment: MainAxisAlignment.spaceEvenly,
                crossAxisAlignment: CrossAxisAlignment.center,
                children: <Widget>[
                  SizedBox(
                    width: GV.globalW/3,
                    height: 1.0,
                    child: const DecoratedBox(
                      decoration: BoxDecoration(
                        color: Colors.white,
                      ),
                    ),
                  ),
                  const Text("ou",
                    style: TextStyle(fontSize: 15.0, fontWeight: FontWeight.w300,),),
                  SizedBox(
                    width: GV.globalW/3,
                    height: 1.0,
                    child: const DecoratedBox(
                      decoration: BoxDecoration(
                        color: Colors.white,
                      ),
                    ),
                  ),
                ],
              ),
              _googleSignIn(),
            ],
          ),
        ),
      );

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      resizeToAvoidBottomInset: false,
      body: Stack(
        children: <Widget>[
          _body(),
          _showCircularProgress(),
        ],
      ),
    );
  }
}