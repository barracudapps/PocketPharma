import 'dart:async';
import 'package:cloud_firestore/cloud_firestore.dart';
import 'package:firebase_auth/firebase_auth.dart';
import 'package:firebase_database/firebase_database.dart';
import 'package:google_sign_in/google_sign_in.dart';

abstract class AuthImpl {
  Future<String> googleSignIn();
  Future<String> signIn(String email, String password);
  Future<String> signUp(String email, String password);
  Future<void> resetPassword(String email);
  Future<User?> getCurrentUser();
  Future<String> getCurrentUserID();
  Future<String> getCurrentEmail();
  Future<void> signOut();
}

class Auth implements AuthImpl {
  final FirebaseAuth _firebaseAuth = FirebaseAuth.instance;
  final DatabaseReference _databaseReference = FirebaseDatabase.instance.ref();

  Future<String> googleSignIn() async {
    String uid = "";
    try {
      final gUser = await GoogleSignIn().signIn();
      print("HERE 2");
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
      print("PROBLEM HERE");
      print(e);
    }
    return uid;
  }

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

  Future<void> resetPassword(String email) async {
    try {
      await _firebaseAuth.sendPasswordResetEmail(email: email);
    } catch (e){
      print(e);
    }
  }

  Future<User?> getCurrentUser() async => await _firebaseAuth.currentUser;

  Future<String> getCurrentUserID() => getCurrentUser().then((user) => user!.uid);

  Future<String> getCurrentEmail() => getCurrentUser().then((user) => user!.email!);

  Future<void> signOut() async {
    await GoogleSignIn().signOut();
    await FirebaseAuth.instance.signOut();
  }
}