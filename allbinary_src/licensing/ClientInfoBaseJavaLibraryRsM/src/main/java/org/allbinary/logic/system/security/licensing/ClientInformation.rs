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
// package org.allbinary.logic.system.security.licensing
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::TsUtil::TsUtil;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::logic::string::StringUtil::StringUtil;
use crate::org::allbinary::logic::system::hardware::HardwareInterface::HardwareInterface;
use crate::org::allbinary::logic::system::hardware::SystemHardwareFactory::SystemHardwareFactory;
use crate::org::allbinary::logic::system::os::GenericOperatingSystem::GenericOperatingSystem;
use crate::org::allbinary::logic::system::os::NoOperatingSystem::NoOperatingSystem;
use crate::org::allbinary::string::CommonSeps::CommonSeps;
use crate::org::allbinary::util::BasicArrayList::BasicArrayList;
use crate::org::allbinary::util::BasicArrayListUtil::BasicArrayListUtil;
use crate::org::allbinary::logic::StdUtil::StdUtil;
use crate::org::allbinary::util::ABHashtable::ABHashtable;
use super::AbeClientInformationInterface::AbeClientInformationInterface;
use super::AbeClientInformationData::AbeClientInformationData;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

// This is the information sent to the license server
pub struct ClientInformation {
    pub operatingSystemInterface: Option<Rc<RefCell<dyn crate::org::allbinary::logic::system::os::GenericOperatingSystem::GenericOperatingSystemDyn>>>,
    pub tsUtil: Option<Rc<RefCell<TsUtil>>>,
    pub name: String,
    pub shortName: String,
    pub version: String,
    pub specialName: String,
    pub hardSale: bool,
    pub licenseId: String,
    pub licenseServers: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of ClientInformation
impl crate::java::lang::JavaCycles::JavaTrace for ClientInformation {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.operatingSystemInterface, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.tsUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.licenseServers, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.operatingSystemInterface);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.tsUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.licenseServers);
    }
}

impl AbeClientInformationInterface for ClientInformation {
    fn init(&mut self) { Self::init(self) }
    fn getOperatingSystemInterface(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::logic::system::os::GenericOperatingSystem::GenericOperatingSystemDyn>>> { Self::getOperatingSystemInterface(self) }
    fn getName(&mut self) -> String { Self::getName(self) }
    fn getSpecialName(&mut self) -> String { Self::getSpecialName(self) }
    fn getVersion(&mut self) -> String { Self::getVersion(self) }
    fn getLicenseId(&mut self) -> String { Self::getLicenseId(self) }
    fn getLicenseServers(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> { Self::getLicenseServers(self) }
    fn getLicenseServer(&mut self, mut index: i32) -> String { Self::getLicenseServer(self, index) }
    fn getNumberOfLicenseServers(&mut self) -> i32 { Self::getNumberOfLicenseServers(self) }
    fn toHashtable(&mut self) -> Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>> { Self::toHashtable(self) }
    fn isSameId(&mut self, mut alicenseId: String) -> bool { Self::isSameId(self, alicenseId) }
    fn isLargerOrDifferentServerList(&mut self, mut list: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>) -> bool { Self::isLargerOrDifferentServerList(self, list) }
    fn isHardSale(&mut self) -> bool { Self::isHardSale(self) }
    fn toShortString(&mut self) -> String { Self::toShortString(self) }
}

impl ClientInformation {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn new_struct(mut name: String, mut version: String, mut specialName: String, mut shortName: String) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(name, version, specialName, shortName);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut name: String, mut version: String, mut specialName: String, mut shortName: String) {
        let this: &mut Self = self;
        this.operatingSystemInterface = crate::org::allbinary::logic::system::os::NoOperatingSystem::NoOperatingSystem_NO_OPERATING_SYSTEM.with(Clone::clone).clone();
        this.tsUtil = TsUtil::getInstance();
        this.hardSale = true;
        this.licenseId = ({ let java_field = jcall!(StringUtil::getInstance()).EMPTY_STRING.clone(); java_field }).clone();
        this.licenseServers = jcall!(BasicArrayListUtil::getInstance()).getImmutableInstance();
        this.name = name.clone();
        this.version = version.clone();
        this.specialName = specialName.clone();
        this.shortName = { let java_value = (jcall!(StringMaker::new()).append(shortName.clone()).append(({ let java_field = jcall!(CommonSeps::getInstance()).UNDERSCORE.clone(); java_field }).clone()).append(version.clone()).toString()).clone(); java_value };
        { let java_arguments = (); <dyn crate::org::allbinary::logic::system::security::licensing::ClientInformation::ClientInformationDyn>::init(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::logic::system::security::licensing::ClientInformation::ClientInformationDyn>(crate::java::lang::JavaSelf::java_self_address(&*this), this)) };
    }

    pub fn new(mut name: String, mut version: String, mut specialName: String, mut shortName: String) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(name, version, specialName, shortName);
        this
    }
    

    pub fn init(&mut self) {
    }
    

    pub fn getOperatingSystemInterface(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::logic::system::os::GenericOperatingSystem::GenericOperatingSystemDyn>>> {
        return self.operatingSystemInterface.clone();
    }
    

    pub fn getName(&mut self) -> String {
        return self.name.clone();
    }
    

    pub fn getSpecialName(&mut self) -> String {
        return self.specialName.clone();
    }
    

    pub fn getVersion(&mut self) -> String {
        return self.version.clone();
    }
    

    pub fn getLicenseId(&mut self) -> String {
        return self.licenseId.clone();
    }
    

    pub fn getLicenseServers(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> {
        return self.licenseServers.clone();
    }
    

    pub fn getLicenseServer(&mut self, mut index: i32) -> String {
        return { let java_object = (jcall!(self.licenseServers).as_BasicArrayList_mut().objectArray[(index) as usize]).clone(); java_object.map(|object| object.borrow().downcast_ref::<String>().cloned().expect("ClassCastException: not a String")).unwrap_or_default() };
    }
    

    pub fn getNumberOfLicenseServers(&mut self) -> i32 {
        return jcall!(self.licenseServers).size();
    }
    

    pub fn toHashtable(&mut self) -> Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>> {
        let mut abeClientInformationData: Option<Rc<RefCell<AbeClientInformationData>>> = AbeClientInformationData::getInstance();
        let mut genericOperatingSystem: Option<Rc<RefCell<dyn crate::org::allbinary::logic::system::os::GenericOperatingSystem::GenericOperatingSystemDyn>>> = { let java_arguments = (); <dyn crate::org::allbinary::logic::system::security::licensing::ClientInformation::ClientInformationDyn>::getOperatingSystemInterface(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::logic::system::security::licensing::ClientInformation::ClientInformationDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
        let mut clientInfoHashtable: Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>> = jcall!(StdUtil::getInstance()).createHashtable();
        jcall!(clientInfoHashtable).put(crate::java_into_object(({ let java_field = jcall!(abeClientInformationData).NAME.clone(); java_field }).clone()), crate::java_into_object(self.name.clone()));
        jcall!(clientInfoHashtable).put(crate::java_into_object(({ let java_field = jcall!(abeClientInformationData).VERSION.clone(); java_field }).clone()), crate::java_into_object(self.version.clone()));
        jcall!(clientInfoHashtable).put(crate::java_into_object(({ let java_field = jcall!(abeClientInformationData).SPECIALNAME.clone(); java_field }).clone()), crate::java_into_object(self.specialName.clone()));
        { let java_receiver = clientInfoHashtable.clone(); let java_arguments = (crate::java_into_object(({ let java_field = jcall!(abeClientInformationData).LICENSEID.clone(); java_field }).clone()), { let java_argument = crate::java_into_object({ let java_arguments = (); <dyn crate::org::allbinary::logic::system::security::licensing::ClientInformation::ClientInformationDyn>::getLicenseId(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::logic::system::security::licensing::ClientInformation::ClientInformationDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }); java_argument },); jcall!(java_receiver).put(java_arguments.0, java_arguments.1); };
        { let java_receiver = clientInfoHashtable.clone(); let java_arguments = (crate::java_into_object(({ let java_field = jcall!(abeClientInformationData).OSNAME.clone(); java_field }).clone()), { let java_argument = crate::java_into_object(jcall!(genericOperatingSystem).as_GenericOperatingSystem_mut().getName()); java_argument },); jcall!(java_receiver).put(java_arguments.0, java_arguments.1); };
        { let java_receiver = clientInfoHashtable.clone(); let java_arguments = (crate::java_into_object(({ let java_field = jcall!(abeClientInformationData).OSARCH.clone(); java_field }).clone()), { let java_argument = crate::java_into_object(jcall!(genericOperatingSystem).as_GenericOperatingSystem_mut().getArch()); java_argument },); jcall!(java_receiver).put(java_arguments.0, java_arguments.1); };
        { let java_receiver = clientInfoHashtable.clone(); let java_arguments = (crate::java_into_object(({ let java_field = jcall!(abeClientInformationData).OSVERSION.clone(); java_field }).clone()), { let java_argument = crate::java_into_object(jcall!(genericOperatingSystem).as_GenericOperatingSystem_mut().getVersion()); java_argument },); jcall!(java_receiver).put(java_arguments.0, java_arguments.1); };
        { let java_receiver = clientInfoHashtable.clone(); let java_arguments = (crate::java_into_object(({ let java_field = jcall!(abeClientInformationData).OS.clone(); java_field }).clone()), crate::java_into_object(jcall!(genericOperatingSystem).as_GenericOperatingSystem_mut().toString()),); jcall!(java_receiver).put(java_arguments.0, java_arguments.1); };
        let mut hardwareInterface: Option<Rc<RefCell<dyn HardwareInterface>>> = jcall!(SystemHardwareFactory::getInstance()).getInstance1(genericOperatingSystem.clone());
        let mut hardwareString: String = jcall!(hardwareInterface).toString();
        jcall!(clientInfoHashtable).put(crate::java_into_object(({ let java_field = jcall!(abeClientInformationData).HARDWARE.clone(); java_field }).clone()), crate::java_into_object(hardwareString.clone()));
        return clientInfoHashtable.clone();
    }
    

    pub fn isSameId(&mut self, mut alicenseId: String) -> bool {
        if ({ let java_value = { let left = ({ let java_arguments = (); <dyn crate::org::allbinary::logic::system::security::licensing::ClientInformation::ClientInformationDyn>::getLicenseId(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::logic::system::security::licensing::ClientInformation::ClientInformationDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }).clone(); let right = (alicenseId).clone(); let mut left_units = left.encode_utf16(); let mut right_units = right.encode_utf16(); loop { match (left_units.next(), right_units.next()) { (Some(a), Some(b)) if a != b => break a as i32 - b as i32, (Some(_), Some(_)) => {}, (None, None) => break 0, _ => break left.encode_utf16().count() as i32 - right.encode_utf16().count() as i32 } } }; java_value }) == 0 {
            return true;
        } else {
            return false;
        }
    }
    

    pub fn isLargerOrDifferentServerList(&mut self, mut list: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>) -> bool {
        let mut size: i32 = jcall!(list).size() - 1;
        let mut currentSize: i32 = jcall!(self.licenseServers).size() - 1;
        if size > currentSize {
            return true;
        }
        for index in (0..=size).rev() {
            let mut newServerName: String = { let java_object = (jcall!(list).as_BasicArrayList_mut().objectArray[(index) as usize]).clone(); java_object.map(|object| object.borrow().downcast_ref::<String>().cloned().expect("ClassCastException: not a String")).unwrap_or_default() };
            for index2 in (0..=currentSize).rev() {
                let mut nextOldServerName: String = { let java_object = (jcall!(self.licenseServers).as_BasicArrayList_mut().objectArray[(index) as usize]).clone(); java_object.map(|object| object.borrow().downcast_ref::<String>().cloned().expect("ClassCastException: not a String")).unwrap_or_default() };
                if { let left = (newServerName).clone(); let right = (nextOldServerName).clone(); let mut left_units = left.encode_utf16(); let mut right_units = right.encode_utf16(); loop { match (left_units.next(), right_units.next()) { (Some(a), Some(b)) if a != b => break a as i32 - b as i32, (Some(_), Some(_)) => {}, (None, None) => break 0, _ => break left.encode_utf16().count() as i32 - right.encode_utf16().count() as i32 } } } != 0 {
                    return true;
                }
            }
        }
        return false;
    }
    

    pub fn setHardSale(&mut self, mut hardSale: bool) {
        self.hardSale = hardSale.clone();
    }
    

    pub fn isHardSale(&mut self) -> bool {
        return self.hardSale.clone();
    }
    

    pub fn setOperatingSystemInterface(&mut self, mut operatingSystemInterface: Option<Rc<RefCell<dyn crate::org::allbinary::logic::system::os::GenericOperatingSystem::GenericOperatingSystemDyn>>>) {
        self.operatingSystemInterface = operatingSystemInterface.clone();
    }
    

    pub fn setLicenseId(&mut self, mut licenseId: String) {
        self.licenseId = licenseId.clone();
    }
    

    pub fn setLicenseServers(&mut self, mut licenseServers: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>) {
        self.licenseServers = licenseServers.clone();
    }
    

    pub fn toShortString(&mut self) -> String {
        return self.shortName.clone();
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn AbeClientInformationInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn AbeClientInformationInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " ClientInformation ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::logic::system::security::licensing::ClientInformation::ClientInformationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::logic::system::security::licensing::ClientInformation::ClientInformationDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            operatingSystemInterface: None,
            tsUtil: None,
            name: String::new(),
            shortName: String::new(),
            version: String::new(),
            specialName: String::new(),
            hardSale: false,
            licenseId: String::new(),
            licenseServers: None,
        }
    }
}
pub trait ClientInformationDyn: std::any::Any + crate::org::allbinary::logic::system::security::licensing::AbeClientInformationInterface::AbeClientInformationInterface {
    fn as_ClientInformation(&self) -> &ClientInformation;
    fn as_ClientInformation_mut(&mut self) -> &mut ClientInformation;
    fn setHardSale(&mut self, mut hardSale: bool) { ClientInformation::setHardSale(self.as_ClientInformation_mut(), hardSale) }
    fn setOperatingSystemInterface(&mut self, mut operatingSystemInterface: Option<Rc<RefCell<dyn crate::org::allbinary::logic::system::os::GenericOperatingSystem::GenericOperatingSystemDyn>>>) { ClientInformation::setOperatingSystemInterface(self.as_ClientInformation_mut(), operatingSystemInterface) }
    fn setLicenseId(&mut self, mut licenseId: String) { ClientInformation::setLicenseId(self.as_ClientInformation_mut(), licenseId) }
    fn setLicenseServers(&mut self, mut licenseServers: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>) { ClientInformation::setLicenseServers(self.as_ClientInformation_mut(), licenseServers) }
}
impl ClientInformationDyn for ClientInformation {
    fn as_ClientInformation(&self) -> &ClientInformation { self }
    fn as_ClientInformation_mut(&mut self) -> &mut ClientInformation { self }
}


