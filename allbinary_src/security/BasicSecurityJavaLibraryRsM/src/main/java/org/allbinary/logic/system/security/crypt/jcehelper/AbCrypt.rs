//
// AllBinary Open License Version 1
// Copyright (c) 2011 AllBinary
// 
// By agreeing to this license you and any business entity you represent are
// legally bound to the AllBinary Open License Version 1 legal agreement.
// 
// You may obtain the AllBinary Open License Version 1 legal agreement from
// AllBinary or the root directory of AllBinary's AllBinary Platform repository.
// 
// Created By: Travis Berthelot
//  
// Generated Code Do Not Modify
// package org.allbinary.logic.system.security.crypt.jcehelper
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::java::security::Security::Security;
use crate::java::security::spec::KeySpec::KeySpec;
use crate::javax::crypto::Cipher::Cipher;
use crate::javax::crypto::SecretKey::SecretKey;
use crate::javax::crypto::SecretKeyFactory::SecretKeyFactory;
use crate::org::allbinary::TsUtil::TsUtil;
use crate::org::allbinary::init::crypt::jcehelper::CryptInterface::CryptInterface;
use crate::org::allbinary::logic::NullUtil::NullUtil;
use crate::org::allbinary::logic::communication::log::PreLogUtil::PreLogUtil;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::org::bouncycastle::jce::provider::BouncyCastleProvider::BouncyCastleProvider;
use crate::java::lang::Exception::*;
use super::BaseSecretComposite::BaseSecretComposite;
use super::SecretComposite::SecretComposite;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct AbCrypt {
    pub tsUtil: Option<Rc<RefCell<TsUtil>>>,
    pub secretComposite: Option<Rc<RefCell<dyn crate::org::allbinary::logic::system::security::crypt::jcehelper::BaseSecretComposite::BaseSecretCompositeDyn>>>,
    pub algorithm: String,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of AbCrypt
impl crate::java::lang::JavaCycles::JavaTrace for AbCrypt {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.tsUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.secretComposite, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.tsUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.secretComposite);
    }
}

impl CryptInterface for AbCrypt {
    fn encrypt(&mut self, mut array: Vec<i8>) -> Vec<i8> { Self::encrypt(self, array) }
    fn decrypt(&mut self, mut array: Vec<i8>) -> Vec<i8> { Self::decrypt(self, array) }
}

impl AbCrypt {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn new_struct(mut algorithm: String) -> Self {
        let mut this = Self {
            tsUtil: None,
            secretComposite: None,
            algorithm: String::new(),
        };
        this.tsUtil = TsUtil::getInstance();
        this.secretComposite = crate::org::allbinary::logic::system::security::crypt::jcehelper::BaseSecretComposite::BaseSecretComposite_NULL_SECRET_COMPOSITE.with(Clone::clone).clone();
        this.algorithm = algorithm.clone();
        this
    }

    pub fn new(mut algorithm: String) -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct(algorithm))))
    }
    

    pub fn init(&mut self, mut keyAsString: String) {
        let mut commonStrings: Option<Rc<RefCell<CommonStrings>>> = CommonStrings::getInstance();
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                Security::addProvider(BouncyCastleProvider::new());
            })) {
                Ok(_) => {}
                Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

                PreLogUtil::putOE(({ let java_field = jcall!(commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(commonStrings).INIT.clone(); java_field }).clone(), crate::java_into_object(e.clone()));
                }
            }
            let mut key: Vec<i8> = jcall!(self.tsUtil).getByteArray(keyAsString.clone());
            let mut keySpec: Option<Rc<RefCell<dyn KeySpec>>> = jcall!(KeySpecFactory::KeySpecFactory::getInstance()).getInstance2(self.algorithm.clone(), key.clone());
            let mut keyFactory: Option<Rc<RefCell<SecretKeyFactory>>> = SecretKeyFactory::getInstance(self.algorithm.clone());
            let mut secretKey: Option<Rc<RefCell<dyn SecretKey>>> = jcall!(keyFactory).generateSecret(keySpec.clone());
            let mut cipher: Option<Rc<RefCell<Cipher>>> = Cipher::getInstance(self.algorithm.clone());
            self.secretComposite = SecretComposite::new(secretKey.clone(), cipher.clone(), key.clone()).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::logic::system::security::crypt::jcehelper::BaseSecretComposite::BaseSecretCompositeDyn>>);
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            PreLogUtil::putOE(String::from("init Failed"), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(commonStrings).INIT.clone(); java_field }).clone(), crate::java_into_object(e.clone()));
            }
        }
    }
    

    pub fn encrypt(&mut self, mut array: Vec<i8>) -> Vec<i8> {
        let java_try_result = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            return Some(jcall!(self.secretComposite).encrypt(array.clone()));
        })) {
            Ok(java_return) => java_return,
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            PreLogUtil::putOE(String::from("Encrypt Failed"), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("encrypt"), crate::java_into_object(e.clone()));
            return ({ let java_field = jcall!(NullUtil::getInstance()).NULL_BYTE_ARRAY.clone(); java_field }).clone();
            None
            }
        };if let Some(java_return) = java_try_result { return java_return; }unreachable!("try statement")
    }
    

    pub fn decrypt(&mut self, mut array: Vec<i8>) -> Vec<i8> {
        let java_try_result = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            return Some(jcall!(self.secretComposite).decrypt(array.clone()));
        })) {
            Ok(java_return) => java_return,
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            PreLogUtil::putOE(String::from("decrypt Failed"), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("decrypt"), crate::java_into_object(e.clone()));
            return ({ let java_field = jcall!(NullUtil::getInstance()).NULL_BYTE_ARRAY.clone(); java_field }).clone();
            None
            }
        };if let Some(java_return) = java_try_result { return java_return; }unreachable!("try statement")
    }
}

