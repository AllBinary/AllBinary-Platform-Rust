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
// package org.allbinary.business.user.modules.customer.affiliate
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::java::util::HashMap::HashMap;
use crate::org::allbinary::business::advertisement::affiliate::sales::AffiliateSales::AffiliateSales;
use crate::org::allbinary::business::user::modules::User::User;
use crate::org::allbinary::logic::communication::http::request::session::WeblisketSessionInterface::WeblisketSessionInterface;
use crate::java::lang::Exception::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct AffiliateUser {
    pub base: User,
    pub affiliateSales: Option<Rc<RefCell<AffiliateSales>>>,
}


impl AffiliateUser {
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            base: User::new_struct(),
            affiliateSales: None,
        };
        // super(...) is in the struct literal above
        this.affiliateSales = AffiliateSales::new();
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct())))
    }
    

    pub fn new_struct1(mut userHashMap: Option<Rc<RefCell<HashMap<crate::JavaObject, crate::JavaObject>>>>) -> Self {
        let mut this = Self {
            base: User::new_struct1_HashMap(userHashMap.clone()),
            affiliateSales: None,
        };
        // super(...) is in the struct literal above
        this.affiliateSales = AffiliateSales::new();
        this
    }

    pub fn new1(mut userHashMap: Option<Rc<RefCell<HashMap<crate::JavaObject, crate::JavaObject>>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct1(userHashMap))))
    }
    

    pub fn validateSession(&mut self, mut weblisketSession: Option<Rc<RefCell<dyn WeblisketSessionInterface>>>) {
        { let java_arguments = (weblisketSession.clone(),); self.base.validateSession(java_arguments.0) };
        self.updateSession(weblisketSession.clone());
    }
    

    pub fn updateSession(&mut self, mut weblisketSession: Option<Rc<RefCell<dyn WeblisketSessionInterface>>>) {
        jcall!(weblisketSession).setStoreName(self.getPermissions());
    }
    

    pub fn isSessionValid(&mut self) -> Option<bool> {
        return jcall!(self.affiliateSales).isValid();
    }
}
impl std::ops::Deref for AffiliateUser {
    type Target = User;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for AffiliateUser {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::business::user::modules::User::UserDyn for AffiliateUser {
    fn as_User(&self) -> &crate::org::allbinary::business::user::modules::User::User { &self.base }
    fn as_User_mut(&mut self) -> &mut crate::org::allbinary::business::user::modules::User::User { &mut self.base }
    fn validateSession(&mut self, mut weblisketSession: Option<Rc<RefCell<dyn WeblisketSessionInterface>>>) { Self::validateSession(self, weblisketSession) }
    fn updateSession(&mut self, mut weblisketSession: Option<Rc<RefCell<dyn WeblisketSessionInterface>>>) { Self::updateSession(self, weblisketSession) }
    fn isSessionValid(&mut self) -> Option<bool> { Self::isSessionValid(self) }
}


