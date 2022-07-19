import 'dart:async';
import 'package:cloud_firestore/cloud_firestore.dart';
import 'package:firebase_auth/firebase_auth.dart';
import 'package:firebase_storage/firebase_storage.dart';
import 'package:flutter/foundation.dart';
import 'package:google_sign_in/google_sign_in.dart';

import '../tools/medication.dart';
import '../tools/medslist.dart';

abstract class AuthImpl {
  Future<String> googleSignIn();
  Future<String> signIn(String email, String password);
  Future<String> signUp(String email, String password);
  Future<void> resetPassword(String email);
  Future<User?> getCurrentUser();
  Future<String> getCurrentUserID();
  Future<String> getCurrentEmail();
  Future<void> signOut();

  /////////// DATABASE ////////////
  Future<void> getMeds();
}

class Auth implements AuthImpl {
  final FirebaseAuth _firebaseAuth = FirebaseAuth.instance;

  /// It signs in the user using Google Sign In.
  ///
  /// Returns:
  ///   The user's ID.
  Future<String> googleSignIn() async {
    String uid = "";
    try {
      final gUser = await GoogleSignIn().signIn();
      final gSA = await gUser?.authentication;
      if(gSA != null) {
        final credential = GoogleAuthProvider.credential(
          accessToken: gSA.accessToken,
          idToken: gSA.idToken,
        );
        await _firebaseAuth.signInWithCredential(credential);
        uid = await getCurrentUserID();
      }
    }catch (e){
      print(e);
    }
    return uid;
  }

  /// A function that takes in two strings and returns a future string.
  ///
  /// Args:
  ///   email (String): The email of the user.
  ///   password (String): The password of the user.
   Future<String> signIn(String email, String password) async {
    String uid = "";
    try {
      _firebaseAuth.signInWithEmailAndPassword(email: email, password: password)
          .then((res) => uid = res.user!.uid);
    } catch (e){
      print(e);
    }
     return uid;
  }

  /// A function that takes in two parameters, email and password, and returns a
  /// Future<String>
  ///
  /// Args:
  ///   email (String): The email address of the user.
  ///   password (String): The password for the user.
  Future<String> signUp(String email, String password) async {
    String uid = "" ;
    try {
      _firebaseAuth.createUserWithEmailAndPassword(
          email: email, password: password).then((res) {
        res.user!.sendEmailVerification();
        uid = res.user!.uid;
      });
    }catch(e){
      print(e);
    }
    return uid;
  }

  /// It resets the password of the user.
  ///
  /// Args:
  ///   email (String): The email address of the user who wants to reset their
  /// password.
  Future<void> resetPassword(String email) async {
    try {
      await _firebaseAuth.sendPasswordResetEmail(email: email);
    } catch (e){
      print(e);
    }
  }

  /// Get the current user from Firebase Auth, and if there is one, return it as a
  /// User object, otherwise return null.
  Future<User?> getCurrentUser() async => await _firebaseAuth.currentUser;

  /// Get the current user, then get the user's ID.
  Future<String> getCurrentUserID() => getCurrentUser().then((user) => user!.uid);

  /// Get the current user, then get the email of that user.
  Future<String> getCurrentEmail() => getCurrentUser().then((user) => user!.email!);

  /// It signs out the user from the app.
  Future<void> signOut() async {
    await GoogleSignIn().signOut();
    await FirebaseAuth.instance.signOut();
  }

  /////////// DATABASE ////////////

  Future<void> getMeds() async{
    List<String> _symptoms = [];
    try {
      await FirebaseFirestore.instance.collection('symptoms').doc("symptomsList").get().then((value) =>
          value.data()!.forEach((key, value) =>
              _symptoms.add(value.toString())
          )
      );
    }catch(e){
      _symptoms = [];
    }
    try {
      await FirebaseFirestore.instance.collection('meds').get().then((value) async {
        if (value.docs.isNotEmpty){
          for (var el in value.docs) {
            late String _imageLink;
            List<String> _sym = [];
            List<String> _cond = [];
            List<double> _price = [];

            for(int i = 0; i < el["symptoms"].length; i++){
              _sym.add(_symptoms[el["symptoms"][i]-1]);
            }
            el["conditions"].forEach((cond) => _cond.add(cond));
            el["price"].forEach((price) => _price.add(price));

            await FirebaseStorage.instance.ref().child("meds/"+el['img']+".webp").getDownloadURL().then((link) => _imageLink = link);

            medsList.add(
              Medication(
                image: _imageLink,
                name: el['name'],
                brand: el['brand'],
                use: el['use'],
                doses: el['doses'],
                dosesLeft: el['doses'],
                symptoms: _sym,
                conditions: _cond,
                price: _price,
                prescription: el['prescription'],
                barcode: el['barcode'],
              ),
            );
          }
        }
      });
    }catch(e){
      print("OUPS " +e.toString());
      medsList = [];
    }
    print("MEDSLIST: "+medsList.toString());
  }
}