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
// package org.allbinary.input.automation.actions.script.condition.processors.input
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
// use crate::javax::swing::*;
use crate::org::allbinary::input::KeySingletonFactory::KeySingletonFactory;
use crate::org::allbinary::input::automation::robot::InputRobot::InputRobot;
use crate::org::allbinary::input::automation::robot::InputRobotFactory::InputRobotFactory;
use crate::org::allbinary::input::automation::robot::TempInputRobotNames::TempInputRobotNames;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::logic::string::StringValidationUtil::StringValidationUtil;
use crate::org::allbinary::string::CommonPhoneStrings::CommonPhoneStrings;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
// use crate::java::awt::Dimension::Dimension;
// use crate::java::awt::Insets::Insets;
// use crate::java::awt::event::ActionEvent::ActionEvent;
// use crate::java::awt::event::ActionListener::ActionListener;
// use crate::javax::swing::BorderFactory::BorderFactory;
// use crate::javax::swing::GroupLayout::GroupLayout;
// use crate::javax::swing::JButton::JButton;
// use crate::javax::swing::JComboBox::JComboBox;
// use crate::javax::swing::JDialog::JDialog;
// use crate::javax::swing::JLabel::JLabel;
// use crate::javax::swing::JPanel::JPanel;
// use crate::javax::swing::JRadioButton::JRadioButton;
// use crate::javax::swing::JTextField::JTextField;
// use crate::javax::swing::LayoutStyle::LayoutStyle;
// use crate::javax::swing::SwingConstants::SwingConstants;
use crate::java::lang::Exception::*;
use super::KeyboardActionScriptInputInterface::KeyboardActionScriptInputInterface;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct KeyboardActionScriptInputJPanel {
    pub base: JPanel,
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
    pub commonStrings: Option<Rc<RefCell<CommonStrings>>>,
    pub keyActionScriptInputInterface: Option<Rc<RefCell<dyn KeyboardActionScriptInputInterface>>>,
    pub addKeyJLabel: Option<Rc<RefCell<JLabel>>>,
    pub delayBetweenJLabel: Option<Rc<RefCell<JLabel>>>,
    pub delayJTextField: Option<Rc<RefCell<JTextField>>>,
    pub holdTimeJLabel: Option<Rc<RefCell<JLabel>>>,
    pub inputAutomationTypeJComboBox: Option<Rc<RefCell<JComboBox>>>,
    pub inputTypeJLabel: Option<Rc<RefCell<JLabel>>>,
    pub jLabel1: Option<Rc<RefCell<JLabel>>>,
    pub jPanel1: Option<Rc<RefCell<JPanel>>>,
    pub keyActionJButton: Option<Rc<RefCell<JButton>>>,
    pub keyActionJDialog: Option<Rc<RefCell<JDialog>>>,
    pub keyIntegerJComboBox: Option<Rc<RefCell<JComboBox>>>,
    pub keyNameJComboBox: Option<Rc<RefCell<JComboBox>>>,
    pub normalJRadioButton: Option<Rc<RefCell<JRadioButton>>>,
    pub okJButton: Option<Rc<RefCell<JButton>>>,
    pub pressJRadioButton: Option<Rc<RefCell<JRadioButton>>>,
    pub releaseJRadioButton: Option<Rc<RefCell<JRadioButton>>>,
    pub sequenceJRadioButton: Option<Rc<RefCell<JRadioButton>>>,
    pub simultaneousJRadioButton: Option<Rc<RefCell<JRadioButton>>>,
    pub testJLabel: Option<Rc<RefCell<JLabel>>>,
    pub textJTextField: Option<Rc<RefCell<JTextField>>>,
    pub timeJTextField: Option<Rc<RefCell<JTextField>>>,
    pub titleJLabel: Option<Rc<RefCell<JLabel>>>,
}


impl KeyboardActionScriptInputJPanel {
    

    pub fn new_struct(mut keyActionScriptInputInterface: Option<Rc<RefCell<dyn KeyboardActionScriptInputInterface>>>) -> Self {
        let mut this = Self {
            base: JPanel::new_struct(),
            logUtil: None,
            commonStrings: None,
            keyActionScriptInputInterface: None,
            addKeyJLabel: None,
            delayBetweenJLabel: None,
            delayJTextField: None,
            holdTimeJLabel: None,
            inputAutomationTypeJComboBox: None,
            inputTypeJLabel: None,
            jLabel1: None,
            jPanel1: None,
            keyActionJButton: None,
            keyActionJDialog: None,
            keyIntegerJComboBox: None,
            keyNameJComboBox: None,
            normalJRadioButton: None,
            okJButton: None,
            pressJRadioButton: None,
            releaseJRadioButton: None,
            sequenceJRadioButton: None,
            simultaneousJRadioButton: None,
            testJLabel: None,
            textJTextField: None,
            timeJTextField: None,
            titleJLabel: None,
        };
        this.logUtil = LogUtil::getInstance();
        this.commonStrings = CommonStrings::getInstance();
        jcall!(this.logUtil).putF(({ let java_field = jcall!(this.commonStrings).START.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(this.commonStrings).CONSTRUCTOR.clone(); java_field }).clone());
        this.initComponents();
        this.keyActionScriptInputInterface = keyActionScriptInputInterface.clone();
        let mut defaultComboBoxModel: Option<Rc<RefCell<DefaultComboBoxModel>>> = DefaultComboBoxModel::new();
        jcall!(defaultComboBoxModel).addElement(crate::org::allbinary::input::automation::robot::TempInputRobotNames::TempInputRobotNames_DX_NAME.with(Clone::clone).clone());
        jcall!(defaultComboBoxModel).addElement(crate::org::allbinary::input::automation::robot::InputRobot::InputRobot_NAME.with(Clone::clone).clone());
        jcall!(this.inputAutomationTypeJComboBox).setModel(defaultComboBoxModel.clone());
        { let java_receiver = this.keyNameJComboBox.clone(); let java_arguments = (KeyNameDefaultComboBoxModelFactory::KeyNameDefaultComboBoxModelFactory::getInstance(),); jcall!(java_receiver).setModel(java_arguments.0); };
        { let java_receiver = this.keyIntegerJComboBox.clone(); let java_arguments = (KeyCharDefaultComboBoxModelFactory::KeyCharDefaultComboBoxModelFactory::getInstance(),); jcall!(java_receiver).setModel(java_arguments.0); };
        if jcall!(this.keyActionScriptInputInterface).isNormal() {
            jcall!(this.normalJRadioButton).setSelected(true);
            jcall!(this.pressJRadioButton).setSelected(false);
            jcall!(this.releaseJRadioButton).setSelected(false);
        } else if jcall!(this.keyActionScriptInputInterface).isPress() {
            jcall!(this.normalJRadioButton).setSelected(false);
            jcall!(this.pressJRadioButton).setSelected(true);
            jcall!(this.releaseJRadioButton).setSelected(false);
        } else if jcall!(this.keyActionScriptInputInterface).isRelease() {
            jcall!(this.normalJRadioButton).setSelected(false);
            jcall!(this.pressJRadioButton).setSelected(false);
            jcall!(this.releaseJRadioButton).setSelected(true);
        }
        this.set();
        this
    }

    pub fn new(mut keyActionScriptInputInterface: Option<Rc<RefCell<dyn KeyboardActionScriptInputInterface>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(keyActionScriptInputInterface))))
    }
    

    pub fn set(&mut self) {
        let mut inputTypeComboBoxModel: Option<Rc<RefCell<ComboBoxModel>>> = jcall!(self.inputAutomationTypeJComboBox).getModel();
        jcall!(inputTypeComboBoxModel).setSelectedItem(jcall!(jcall!(self.keyActionScriptInputInterface).getInputRobotInterface()).getName());
        { let java_receiver = self.textJTextField.clone(); let java_arguments = (jcall!(self.keyActionScriptInputInterface).getText(),); jcall!(java_receiver).setText(java_arguments.0); };
        { let java_receiver = self.delayJTextField.clone(); let java_arguments = ((jcall!(self.keyActionScriptInputInterface).getDelayBetweenKeys()).to_string(),); jcall!(java_receiver).setText(java_arguments.0); };
        { let java_receiver = self.timeJTextField.clone(); let java_arguments = ((jcall!(self.keyActionScriptInputInterface).getTime()).to_string(),); jcall!(java_receiver).setText(java_arguments.0); };
        jcall!(self.keyActionScriptInputInterface).log();
    }
    

    // throws Exception
    pub fn updateInputType(&mut self) {
        let mut comboBoxModel: Option<Rc<RefCell<ComboBoxModel>>> = jcall!(self.inputAutomationTypeJComboBox).getModel();
        let mut selectedItem: String = (jcall!(comboBoxModel).getSelectedItem()).clone() /* as String */;
        if !jcall!(StringValidationUtil::getInstance()).isEmpty(selectedItem.clone()) {
            { let java_receiver = self.keyActionScriptInputInterface.clone(); let java_arguments = (jcall!(InputRobotFactory::getInstance()).get1(selectedItem.clone()),); jcall!(java_receiver).setInputRobotInterface(java_arguments.0); };
        }
    }
    

    pub fn getSelectedKey(&mut self) -> Option<i32> {
        let mut comboBoxModel: Option<Rc<RefCell<ComboBoxModel>>> = jcall!(self.keyNameJComboBox).getModel();
        let mut selectedItem: String = (jcall!(comboBoxModel).getSelectedItem()).clone() /* as String */;
        if !jcall!(StringValidationUtil::getInstance()).isEmpty(selectedItem.clone()) {
            return { let java_object = (jcall!(KeySingletonFactory::getHashtable()).get(crate::java_into_object(selectedItem.clone()))).clone(); java_object.as_ref().map(|object| { let object = object.borrow(); object.downcast_ref::<i32>().copied().or_else(|| object.downcast_ref::<Option<i32>>().copied().flatten()).expect("ClassCastException") }) };
        }
        return None;
    }
    

    pub fn updateKeys(&mut self) {
        let mut text: String = jcall!(self.textJTextField).getText();
        jcall!(self.keyActionScriptInputInterface).setText(text.clone());
    }
    

    // throws Exception
    pub fn update(&mut self) {
        self.updateInputType();
        self.updateKeys();
        { let java_receiver = self.keyActionScriptInputInterface.clone(); let java_arguments = (((Some((jcall!(self.timeJTextField).getText()) as i32)).unwrap() as i32),); jcall!(java_receiver).setTime(java_arguments.0); };
        jcall!(self.keyActionScriptInputInterface).log();
    }
    

    pub fn getKeyActionJDialog(&mut self) -> Option<Rc<RefCell<JDialog>>> {
        return self.keyActionJDialog.clone();
    }
    

    pub fn setKeyActionJDialog(&mut self, mut keyActionJDialog: Option<Rc<RefCell<JDialog>>>) {
        self.keyActionJDialog = keyActionJDialog.clone();
    }
    

    pub fn initComponents(&mut self) {
        self.keyActionJDialog = JDialog::new();
        self.titleJLabel = JLabel::new();
        self.addKeyJLabel = JLabel::new();
        self.keyNameJComboBox = JComboBox::new();
        self.timeJTextField = JTextField::new();
        self.holdTimeJLabel = JLabel::new();
        self.inputAutomationTypeJComboBox = JComboBox::new();
        self.inputTypeJLabel = JLabel::new();
        self.delayJTextField = JTextField::new();
        self.delayBetweenJLabel = JLabel::new();
        self.testJLabel = JLabel::new();
        self.textJTextField = JTextField::new();
        self.pressJRadioButton = JRadioButton::new();
        self.releaseJRadioButton = JRadioButton::new();
        self.normalJRadioButton = JRadioButton::new();
        self.simultaneousJRadioButton = JRadioButton::new();
        self.sequenceJRadioButton = JRadioButton::new();
        self.jPanel1 = JPanel::new();
        self.okJButton = JButton::new();
        self.keyIntegerJComboBox = JComboBox::new();
        self.keyActionJButton = JButton::new();
        self.jLabel1 = JLabel::new();
        jcall!(self.keyActionJDialog).setMinimumSize(Dimension::new(255, 280));
        jcall!(self.titleJLabel).setHorizontalAlignment(unsafe { crate::javax::swing::SwingConstants::SwingConstants_CENTER.clone() }.clone());
        jcall!(self.titleJLabel).setText(String::from("Keyboard Input Options"));
        jcall!(self.addKeyJLabel).setText(String::from("Add Key:"));
        jcall!(self.keyNameJComboBox).addActionListener(KeyboardActionScriptInputJPanelAnonymous9::new(self as *const Self as *mut Self, None));
        { let java_receiver = self.timeJTextField.clone(); let java_arguments = (({ let java_field = jcall!(CommonPhoneStrings::getInstance()).ZERO.clone(); java_field }).clone(),); jcall!(java_receiver).setText(java_arguments.0); };
        jcall!(self.holdTimeJLabel).setText(String::from("Hold Time (ms):"));
        jcall!(self.inputTypeJLabel).setText(String::from("Input Type:"));
        { let java_receiver = self.delayJTextField.clone(); let java_arguments = (({ let java_field = jcall!(CommonPhoneStrings::getInstance()).ZERO.clone(); java_field }).clone(),); jcall!(java_receiver).setText(java_arguments.0); };
        jcall!(self.delayBetweenJLabel).setText(String::from("Delay Between Keys (ms):"));
        jcall!(self.testJLabel).setText(String::from("Text:"));
        { let java_receiver = self.textJTextField.clone(); let java_arguments = (({ let java_field = jcall!(CommonPhoneStrings::getInstance()).ZERO.clone(); java_field }).clone(),); jcall!(java_receiver).setText(java_arguments.0); };
        jcall!(self.pressJRadioButton).setText(String::from("Press"));
        { let java_receiver = self.pressJRadioButton.clone(); let java_arguments = (BorderFactory::createEmptyBorder(0, 0, 0, 0),); jcall!(java_receiver).setBorder(java_arguments.0); };
        jcall!(self.pressJRadioButton).setMargin(Insets::new(0, 0, 0, 0));
        jcall!(self.pressJRadioButton).addActionListener(KeyboardActionScriptInputJPanelAnonymous8::new(self as *const Self as *mut Self, None));
        jcall!(self.releaseJRadioButton).setText(String::from("Release"));
        { let java_receiver = self.releaseJRadioButton.clone(); let java_arguments = (BorderFactory::createEmptyBorder(0, 0, 0, 0),); jcall!(java_receiver).setBorder(java_arguments.0); };
        jcall!(self.releaseJRadioButton).setMargin(Insets::new(0, 0, 0, 0));
        jcall!(self.releaseJRadioButton).addActionListener(KeyboardActionScriptInputJPanelAnonymous7::new(self as *const Self as *mut Self, None));
        jcall!(self.normalJRadioButton).setSelected(true);
        jcall!(self.normalJRadioButton).setText(String::from("Normal"));
        { let java_receiver = self.normalJRadioButton.clone(); let java_arguments = (BorderFactory::createEmptyBorder(0, 0, 0, 0),); jcall!(java_receiver).setBorder(java_arguments.0); };
        jcall!(self.normalJRadioButton).setMargin(Insets::new(0, 0, 0, 0));
        jcall!(self.normalJRadioButton).addActionListener(KeyboardActionScriptInputJPanelAnonymous6::new(self as *const Self as *mut Self, None));
        jcall!(self.simultaneousJRadioButton).setSelected(true);
        jcall!(self.simultaneousJRadioButton).setText(String::from("Simultaneous"));
        { let java_receiver = self.simultaneousJRadioButton.clone(); let java_arguments = (BorderFactory::createEmptyBorder(0, 0, 0, 0),); jcall!(java_receiver).setBorder(java_arguments.0); };
        jcall!(self.simultaneousJRadioButton).setMargin(Insets::new(0, 0, 0, 0));
        jcall!(self.simultaneousJRadioButton).addActionListener(KeyboardActionScriptInputJPanelAnonymous5::new(self as *const Self as *mut Self, None));
        jcall!(self.sequenceJRadioButton).setText(String::from("Sequence"));
        { let java_receiver = self.sequenceJRadioButton.clone(); let java_arguments = (BorderFactory::createEmptyBorder(0, 0, 0, 0),); jcall!(java_receiver).setBorder(java_arguments.0); };
        jcall!(self.sequenceJRadioButton).setMargin(Insets::new(0, 0, 0, 0));
        jcall!(self.sequenceJRadioButton).addActionListener(KeyboardActionScriptInputJPanelAnonymous4::new(self as *const Self as *mut Self, None));
        jcall!(self.okJButton).setText(String::from("OK"));
        jcall!(self.okJButton).setHorizontalTextPosition(unsafe { crate::javax::swing::SwingConstants::SwingConstants_CENTER.clone() }.clone());
        jcall!(self.okJButton).addActionListener(KeyboardActionScriptInputJPanelAnonymous3::new(self as *const Self as *mut Self, None));
        jcall!(self.jPanel1).add(self.okJButton.clone());
        jcall!(self.keyIntegerJComboBox).addActionListener(KeyboardActionScriptInputJPanelAnonymous2::new(self as *const Self as *mut Self, None));
        let mut keyActionJDialogLayout: Option<Rc<RefCell<GroupLayout>>> = GroupLayout::new(jcall!(self.keyActionJDialog).getContentPane());
        jcall!(jcall!(self.keyActionJDialog).getContentPane()).setLayout(keyActionJDialogLayout.clone());
        jcall!(keyActionJDialogLayout).setHorizontalGroup(jcall!(jcall!(jcall!(jcall!(keyActionJDialogLayout).createParallelGroup(({ let java_field = jcall!(unsafe { crate::javax::swing::GroupLayout::GroupLayout_Alignment.clone() }).LEADING.clone(); java_field }).clone())).addGroup(jcall!(jcall!(jcall!(jcall!(keyActionJDialogLayout).createSequentialGroup()).addContainerGap()).addGroup(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(keyActionJDialogLayout).createParallelGroup(({ let java_field = jcall!(unsafe { crate::javax::swing::GroupLayout::GroupLayout_Alignment.clone() }).LEADING.clone(); java_field }).clone())).addGroup(jcall!(jcall!(jcall!(jcall!(keyActionJDialogLayout).createSequentialGroup()).addGroup(jcall!(jcall!(jcall!(keyActionJDialogLayout).createParallelGroup(({ let java_field = jcall!(unsafe { crate::javax::swing::GroupLayout::GroupLayout_Alignment.clone() }).LEADING.clone(); java_field }).clone(), false)).addComponent(self.addKeyJLabel.clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_DEFAULT_SIZE.clone() }.clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_DEFAULT_SIZE.clone() }.clone(), i16::MAX.clone())).addComponent(self.inputTypeJLabel.clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_DEFAULT_SIZE.clone() }.clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_DEFAULT_SIZE.clone() }.clone(), i16::MAX.clone()))).addPreferredGap(({ let java_field = jcall!(unsafe { crate::javax::swing::LayoutStyle::LayoutStyle_ComponentPlacement.clone() }).RELATED.clone(); java_field }).clone())).addGroup(jcall!(jcall!(jcall!(jcall!(keyActionJDialogLayout).createParallelGroup(({ let java_field = jcall!(unsafe { crate::javax::swing::GroupLayout::GroupLayout_Alignment.clone() }).TRAILING.clone(); java_field }).clone())).addComponent(self.inputAutomationTypeJComboBox.clone(), 0, 148, i16::MAX.clone())).addComponent(self.textJTextField.clone(), ({ let java_field = jcall!(unsafe { crate::javax::swing::GroupLayout::GroupLayout_Alignment.clone() }).LEADING.clone(); java_field }).clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_DEFAULT_SIZE.clone() }.clone(), 148, i16::MAX.clone())).addGroup(jcall!(jcall!(jcall!(jcall!(keyActionJDialogLayout).createSequentialGroup()).addComponent(self.keyNameJComboBox.clone(), 0, 101, i16::MAX.clone())).addPreferredGap(({ let java_field = jcall!(unsafe { crate::javax::swing::LayoutStyle::LayoutStyle_ComponentPlacement.clone() }).RELATED.clone(); java_field }).clone())).addComponent(self.keyIntegerJComboBox.clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_PREFERRED_SIZE.clone() }.clone(), 41, unsafe { crate::javax::swing::GroupLayout::GroupLayout_PREFERRED_SIZE.clone() }.clone()))))).addComponent(self.testJLabel.clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_PREFERRED_SIZE.clone() }.clone(), 60, unsafe { crate::javax::swing::GroupLayout::GroupLayout_PREFERRED_SIZE.clone() }.clone())).addGroup(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(keyActionJDialogLayout).createSequentialGroup()).addComponent(self.normalJRadioButton.clone())).addPreferredGap(({ let java_field = jcall!(unsafe { crate::javax::swing::LayoutStyle::LayoutStyle_ComponentPlacement.clone() }).RELATED.clone(); java_field }).clone())).addComponent(self.pressJRadioButton.clone())).addPreferredGap(({ let java_field = jcall!(unsafe { crate::javax::swing::LayoutStyle::LayoutStyle_ComponentPlacement.clone() }).RELATED.clone(); java_field }).clone())).addComponent(self.releaseJRadioButton.clone())).addPreferredGap(({ let java_field = jcall!(unsafe { crate::javax::swing::LayoutStyle::LayoutStyle_ComponentPlacement.clone() }).RELATED.clone(); java_field }).clone(), 48, unsafe { crate::javax::swing::GroupLayout::GroupLayout_PREFERRED_SIZE.clone() }.clone()))).addGroup(({ let java_field = jcall!(unsafe { crate::javax::swing::GroupLayout::GroupLayout_Alignment.clone() }).TRAILING.clone(); java_field }).clone(), jcall!(jcall!(jcall!(jcall!(keyActionJDialogLayout).createSequentialGroup()).addComponent(self.holdTimeJLabel.clone())).addGap(22, 22, 22)).addComponent(self.timeJTextField.clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_DEFAULT_SIZE.clone() }.clone(), 113, i16::MAX.clone()))).addGroup(jcall!(jcall!(jcall!(jcall!(keyActionJDialogLayout).createSequentialGroup()).addComponent(self.delayBetweenJLabel.clone())).addPreferredGap(({ let java_field = jcall!(unsafe { crate::javax::swing::LayoutStyle::LayoutStyle_ComponentPlacement.clone() }).RELATED.clone(); java_field }).clone(), 15, i16::MAX.clone())).addComponent(self.delayJTextField.clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_PREFERRED_SIZE.clone() }.clone(), 68, unsafe { crate::javax::swing::GroupLayout::GroupLayout_PREFERRED_SIZE.clone() }.clone()))).addGroup(jcall!(jcall!(jcall!(jcall!(keyActionJDialogLayout).createSequentialGroup()).addComponent(self.simultaneousJRadioButton.clone())).addPreferredGap(({ let java_field = jcall!(unsafe { crate::javax::swing::LayoutStyle::LayoutStyle_ComponentPlacement.clone() }).RELATED.clone(); java_field }).clone())).addComponent(self.sequenceJRadioButton.clone())))).addContainerGap())).addComponent(self.titleJLabel.clone(), ({ let java_field = jcall!(unsafe { crate::javax::swing::GroupLayout::GroupLayout_Alignment.clone() }).TRAILING.clone(); java_field }).clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_DEFAULT_SIZE.clone() }.clone(), 229, i16::MAX.clone())).addComponent(self.jPanel1.clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_DEFAULT_SIZE.clone() }.clone(), 229, i16::MAX.clone()));
        jcall!(keyActionJDialogLayout).setVerticalGroup(jcall!(jcall!(keyActionJDialogLayout).createParallelGroup(({ let java_field = jcall!(unsafe { crate::javax::swing::GroupLayout::GroupLayout_Alignment.clone() }).LEADING.clone(); java_field }).clone())).addGroup(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(keyActionJDialogLayout).createSequentialGroup()).addComponent(self.titleJLabel.clone())).addPreferredGap(({ let java_field = jcall!(unsafe { crate::javax::swing::LayoutStyle::LayoutStyle_ComponentPlacement.clone() }).RELATED.clone(); java_field }).clone())).addGroup(jcall!(jcall!(jcall!(keyActionJDialogLayout).createParallelGroup(({ let java_field = jcall!(unsafe { crate::javax::swing::GroupLayout::GroupLayout_Alignment.clone() }).BASELINE.clone(); java_field }).clone())).addComponent(self.inputTypeJLabel.clone())).addComponent(self.inputAutomationTypeJComboBox.clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_PREFERRED_SIZE.clone() }.clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_DEFAULT_SIZE.clone() }.clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_PREFERRED_SIZE.clone() }.clone()))).addPreferredGap(({ let java_field = jcall!(unsafe { crate::javax::swing::LayoutStyle::LayoutStyle_ComponentPlacement.clone() }).RELATED.clone(); java_field }).clone())).addGroup(jcall!(jcall!(jcall!(jcall!(keyActionJDialogLayout).createParallelGroup(({ let java_field = jcall!(unsafe { crate::javax::swing::GroupLayout::GroupLayout_Alignment.clone() }).BASELINE.clone(); java_field }).clone())).addComponent(self.addKeyJLabel.clone())).addComponent(self.keyIntegerJComboBox.clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_PREFERRED_SIZE.clone() }.clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_DEFAULT_SIZE.clone() }.clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_PREFERRED_SIZE.clone() }.clone())).addComponent(self.keyNameJComboBox.clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_PREFERRED_SIZE.clone() }.clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_DEFAULT_SIZE.clone() }.clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_PREFERRED_SIZE.clone() }.clone()))).addPreferredGap(({ let java_field = jcall!(unsafe { crate::javax::swing::LayoutStyle::LayoutStyle_ComponentPlacement.clone() }).RELATED.clone(); java_field }).clone())).addGroup(jcall!(jcall!(jcall!(keyActionJDialogLayout).createParallelGroup(({ let java_field = jcall!(unsafe { crate::javax::swing::GroupLayout::GroupLayout_Alignment.clone() }).BASELINE.clone(); java_field }).clone())).addComponent(self.testJLabel.clone())).addComponent(self.textJTextField.clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_PREFERRED_SIZE.clone() }.clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_DEFAULT_SIZE.clone() }.clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_PREFERRED_SIZE.clone() }.clone()))).addPreferredGap(({ let java_field = jcall!(unsafe { crate::javax::swing::LayoutStyle::LayoutStyle_ComponentPlacement.clone() }).RELATED.clone(); java_field }).clone())).addGroup(jcall!(jcall!(jcall!(jcall!(keyActionJDialogLayout).createParallelGroup(({ let java_field = jcall!(unsafe { crate::javax::swing::GroupLayout::GroupLayout_Alignment.clone() }).BASELINE.clone(); java_field }).clone())).addComponent(self.pressJRadioButton.clone())).addComponent(self.normalJRadioButton.clone())).addComponent(self.releaseJRadioButton.clone()))).addPreferredGap(({ let java_field = jcall!(unsafe { crate::javax::swing::LayoutStyle::LayoutStyle_ComponentPlacement.clone() }).RELATED.clone(); java_field }).clone())).addGroup(jcall!(jcall!(jcall!(keyActionJDialogLayout).createParallelGroup(({ let java_field = jcall!(unsafe { crate::javax::swing::GroupLayout::GroupLayout_Alignment.clone() }).BASELINE.clone(); java_field }).clone())).addComponent(self.holdTimeJLabel.clone())).addComponent(self.timeJTextField.clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_PREFERRED_SIZE.clone() }.clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_DEFAULT_SIZE.clone() }.clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_PREFERRED_SIZE.clone() }.clone()))).addPreferredGap(({ let java_field = jcall!(unsafe { crate::javax::swing::LayoutStyle::LayoutStyle_ComponentPlacement.clone() }).RELATED.clone(); java_field }).clone())).addGroup(jcall!(jcall!(jcall!(keyActionJDialogLayout).createParallelGroup(({ let java_field = jcall!(unsafe { crate::javax::swing::GroupLayout::GroupLayout_Alignment.clone() }).BASELINE.clone(); java_field }).clone())).addComponent(self.delayBetweenJLabel.clone())).addComponent(self.delayJTextField.clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_PREFERRED_SIZE.clone() }.clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_DEFAULT_SIZE.clone() }.clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_PREFERRED_SIZE.clone() }.clone()))).addPreferredGap(({ let java_field = jcall!(unsafe { crate::javax::swing::LayoutStyle::LayoutStyle_ComponentPlacement.clone() }).RELATED.clone(); java_field }).clone())).addGroup(jcall!(jcall!(jcall!(keyActionJDialogLayout).createParallelGroup(({ let java_field = jcall!(unsafe { crate::javax::swing::GroupLayout::GroupLayout_Alignment.clone() }).BASELINE.clone(); java_field }).clone())).addComponent(self.simultaneousJRadioButton.clone())).addComponent(self.sequenceJRadioButton.clone()))).addPreferredGap(({ let java_field = jcall!(unsafe { crate::javax::swing::LayoutStyle::LayoutStyle_ComponentPlacement.clone() }).RELATED.clone(); java_field }).clone())).addComponent(self.jPanel1.clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_PREFERRED_SIZE.clone() }.clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_DEFAULT_SIZE.clone() }.clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_PREFERRED_SIZE.clone() }.clone())).addContainerGap()));
        self.setMinimumSize(Dimension::new(100, 0));
        jcall!(self.keyActionJButton).setText(String::from("Edit"));
        jcall!(self.keyActionJButton).addActionListener(KeyboardActionScriptInputJPanelAnonymous1::new(self as *const Self as *mut Self, None));
        jcall!(self.jLabel1).setText(String::from("Key:"));
        let mut layout: Option<Rc<RefCell<GroupLayout>>> = GroupLayout::new(None /* Java this: a &mut self method has no Rc of itself */);
        self.setLayout(layout.clone());
        jcall!(layout).setHorizontalGroup(jcall!(jcall!(layout).createParallelGroup(({ let java_field = jcall!(unsafe { crate::javax::swing::GroupLayout::GroupLayout_Alignment.clone() }).LEADING.clone(); java_field }).clone())).addGroup(jcall!(jcall!(jcall!(jcall!(layout).createSequentialGroup()).addComponent(self.jLabel1.clone())).addPreferredGap(({ let java_field = jcall!(unsafe { crate::javax::swing::LayoutStyle::LayoutStyle_ComponentPlacement.clone() }).RELATED.clone(); java_field }).clone(), 49, i16::MAX.clone())).addComponent(self.keyActionJButton.clone())));
        jcall!(layout).setVerticalGroup(jcall!(jcall!(layout).createParallelGroup(({ let java_field = jcall!(unsafe { crate::javax::swing::GroupLayout::GroupLayout_Alignment.clone() }).LEADING.clone(); java_field }).clone())).addGroup(jcall!(jcall!(jcall!(layout).createParallelGroup(({ let java_field = jcall!(unsafe { crate::javax::swing::GroupLayout::GroupLayout_Alignment.clone() }).BASELINE.clone(); java_field }).clone())).addComponent(self.jLabel1.clone())).addComponent(self.keyActionJButton.clone())));
    }
    

    pub fn prependText(&mut self, mut integer: Option<i32>) {
        if integer.is_some() {
            let mut newKey: String = format!("{}{}", format!("{}{}", String::from("&#"), (integer).expect("NullPointerException").to_string()), String::from(";"));
            { let java_receiver = self.textJTextField.clone(); let java_arguments = (format!("{}{}", newKey, jcall!(self.textJTextField).getText()),); jcall!(java_receiver).setText(java_arguments.0); };
        }
    }
    

    pub fn keyIntegerJComboBoxActionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
        jcall!(self.keyIntegerJComboBox).getSelectedIndex();
        { let java_receiver = self.keyNameJComboBox.clone(); let java_arguments = (jcall!(self.keyIntegerJComboBox).getSelectedIndex(),); jcall!(java_receiver).setSelectedIndex(java_arguments.0); };
    }
    

    pub fn sequenceJRadioButtonActionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
        if jcall!(self.sequenceJRadioButton).isSelected() {
            { let java_receiver = self.delayJTextField.clone(); let java_arguments = (({ let java_field = jcall!(CommonPhoneStrings::getInstance()).ONE.clone(); java_field }).clone(),); jcall!(java_receiver).setText(java_arguments.0); };
            jcall!(self.simultaneousJRadioButton).setSelected(false);
        }
    }
    

    pub fn simultaneousJRadioButtonActionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
        if jcall!(self.simultaneousJRadioButton).isSelected() {
            { let java_receiver = self.delayJTextField.clone(); let java_arguments = (({ let java_field = jcall!(CommonPhoneStrings::getInstance()).ZERO.clone(); java_field }).clone(),); jcall!(java_receiver).setText(java_arguments.0); };
            jcall!(self.sequenceJRadioButton).setSelected(false);
        }
    }
    

    pub fn keyNameJComboBoxActionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
        let mut integer: Option<i32> = self.getSelectedKey();
        self.prependText(integer.clone());
        { let java_receiver = self.keyIntegerJComboBox.clone(); let java_arguments = (jcall!(self.keyNameJComboBox).getSelectedIndex(),); jcall!(java_receiver).setSelectedIndex(java_arguments.0); };
    }
    

    pub fn okJButtonActionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            self.update();
            jcall!(self.getKeyActionJDialog()).setVisible(false);
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            jcall!(self.logUtil).put(({ let java_field = jcall!(self.commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("okButtonActionPerformed"), crate::java_into_object(e.clone()));
            }
        }
    }
    

    pub fn keyActionJButtonActionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
        jcall!(self.getKeyActionJDialog()).setVisible(true);
    }
    

    pub fn normalJRadioButtonActionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
        if jcall!(self.normalJRadioButton).isSelected() {
            jcall!(self.keyActionScriptInputInterface).setNormal();
            jcall!(self.pressJRadioButton).setSelected(false);
            jcall!(self.releaseJRadioButton).setSelected(false);
        }
    }
    

    pub fn releaseJRadioButtonActionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
        if jcall!(self.releaseJRadioButton).isSelected() {
            jcall!(self.keyActionScriptInputInterface).setRelease(true);
            jcall!(self.keyActionScriptInputInterface).setPress(false);
            jcall!(self.pressJRadioButton).setSelected(false);
            jcall!(self.normalJRadioButton).setSelected(false);
        }
    }
    

    pub fn pressJRadioButtonActionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
        if jcall!(self.pressJRadioButton).isSelected() {
            jcall!(self.keyActionScriptInputInterface).setPress(true);
            jcall!(self.keyActionScriptInputInterface).setRelease(false);
            jcall!(self.releaseJRadioButton).setSelected(false);
            jcall!(self.normalJRadioButton).setSelected(false);
        }
    }
}
impl std::ops::Deref for KeyboardActionScriptInputJPanel {
    type Target = JPanel;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for KeyboardActionScriptInputJPanel {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



pub struct KeyboardActionScriptInputJPanelAnonymous1 {
    pub base: ActionListener,
    pub jouter: *mut KeyboardActionScriptInputJPanel,
    pub jouter_rc: Option<Rc<RefCell<KeyboardActionScriptInputJPanel>>>,
}


impl KeyboardActionScriptInputJPanelAnonymous1 {

    pub fn new_struct(jouter: *mut KeyboardActionScriptInputJPanel, jouter_rc: Option<Rc<RefCell<KeyboardActionScriptInputJPanel>>>) -> Self {
        let mut this = Self {
            base: ActionListener::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut KeyboardActionScriptInputJPanel, jouter_rc: Option<Rc<RefCell<KeyboardActionScriptInputJPanel>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone()))))
    }
        

        pub fn actionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
            (unsafe { &mut *self.jouter }).keyActionJButtonActionPerformed(evt.clone());
        }
}
impl std::ops::Deref for KeyboardActionScriptInputJPanelAnonymous1 {
    type Target = ActionListener;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for KeyboardActionScriptInputJPanelAnonymous1 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



pub struct KeyboardActionScriptInputJPanelAnonymous2 {
    pub base: ActionListener,
    pub jouter: *mut KeyboardActionScriptInputJPanel,
    pub jouter_rc: Option<Rc<RefCell<KeyboardActionScriptInputJPanel>>>,
}


impl KeyboardActionScriptInputJPanelAnonymous2 {

    pub fn new_struct(jouter: *mut KeyboardActionScriptInputJPanel, jouter_rc: Option<Rc<RefCell<KeyboardActionScriptInputJPanel>>>) -> Self {
        let mut this = Self {
            base: ActionListener::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut KeyboardActionScriptInputJPanel, jouter_rc: Option<Rc<RefCell<KeyboardActionScriptInputJPanel>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone()))))
    }
        

        pub fn actionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
            (unsafe { &mut *self.jouter }).keyIntegerJComboBoxActionPerformed(evt.clone());
        }
}
impl std::ops::Deref for KeyboardActionScriptInputJPanelAnonymous2 {
    type Target = ActionListener;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for KeyboardActionScriptInputJPanelAnonymous2 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



pub struct KeyboardActionScriptInputJPanelAnonymous3 {
    pub base: ActionListener,
    pub jouter: *mut KeyboardActionScriptInputJPanel,
    pub jouter_rc: Option<Rc<RefCell<KeyboardActionScriptInputJPanel>>>,
}


impl KeyboardActionScriptInputJPanelAnonymous3 {

    pub fn new_struct(jouter: *mut KeyboardActionScriptInputJPanel, jouter_rc: Option<Rc<RefCell<KeyboardActionScriptInputJPanel>>>) -> Self {
        let mut this = Self {
            base: ActionListener::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut KeyboardActionScriptInputJPanel, jouter_rc: Option<Rc<RefCell<KeyboardActionScriptInputJPanel>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone()))))
    }
        

        pub fn actionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
            (unsafe { &mut *self.jouter }).okJButtonActionPerformed(evt.clone());
        }
}
impl std::ops::Deref for KeyboardActionScriptInputJPanelAnonymous3 {
    type Target = ActionListener;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for KeyboardActionScriptInputJPanelAnonymous3 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



pub struct KeyboardActionScriptInputJPanelAnonymous4 {
    pub base: ActionListener,
    pub jouter: *mut KeyboardActionScriptInputJPanel,
    pub jouter_rc: Option<Rc<RefCell<KeyboardActionScriptInputJPanel>>>,
}


impl KeyboardActionScriptInputJPanelAnonymous4 {

    pub fn new_struct(jouter: *mut KeyboardActionScriptInputJPanel, jouter_rc: Option<Rc<RefCell<KeyboardActionScriptInputJPanel>>>) -> Self {
        let mut this = Self {
            base: ActionListener::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut KeyboardActionScriptInputJPanel, jouter_rc: Option<Rc<RefCell<KeyboardActionScriptInputJPanel>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone()))))
    }
        

        pub fn actionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
            (unsafe { &mut *self.jouter }).sequenceJRadioButtonActionPerformed(evt.clone());
        }
}
impl std::ops::Deref for KeyboardActionScriptInputJPanelAnonymous4 {
    type Target = ActionListener;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for KeyboardActionScriptInputJPanelAnonymous4 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



pub struct KeyboardActionScriptInputJPanelAnonymous5 {
    pub base: ActionListener,
    pub jouter: *mut KeyboardActionScriptInputJPanel,
    pub jouter_rc: Option<Rc<RefCell<KeyboardActionScriptInputJPanel>>>,
}


impl KeyboardActionScriptInputJPanelAnonymous5 {

    pub fn new_struct(jouter: *mut KeyboardActionScriptInputJPanel, jouter_rc: Option<Rc<RefCell<KeyboardActionScriptInputJPanel>>>) -> Self {
        let mut this = Self {
            base: ActionListener::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut KeyboardActionScriptInputJPanel, jouter_rc: Option<Rc<RefCell<KeyboardActionScriptInputJPanel>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone()))))
    }
        

        pub fn actionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
            (unsafe { &mut *self.jouter }).simultaneousJRadioButtonActionPerformed(evt.clone());
        }
}
impl std::ops::Deref for KeyboardActionScriptInputJPanelAnonymous5 {
    type Target = ActionListener;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for KeyboardActionScriptInputJPanelAnonymous5 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



pub struct KeyboardActionScriptInputJPanelAnonymous6 {
    pub base: ActionListener,
    pub jouter: *mut KeyboardActionScriptInputJPanel,
    pub jouter_rc: Option<Rc<RefCell<KeyboardActionScriptInputJPanel>>>,
}


impl KeyboardActionScriptInputJPanelAnonymous6 {

    pub fn new_struct(jouter: *mut KeyboardActionScriptInputJPanel, jouter_rc: Option<Rc<RefCell<KeyboardActionScriptInputJPanel>>>) -> Self {
        let mut this = Self {
            base: ActionListener::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut KeyboardActionScriptInputJPanel, jouter_rc: Option<Rc<RefCell<KeyboardActionScriptInputJPanel>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone()))))
    }
        

        pub fn actionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
            (unsafe { &mut *self.jouter }).normalJRadioButtonActionPerformed(evt.clone());
        }
}
impl std::ops::Deref for KeyboardActionScriptInputJPanelAnonymous6 {
    type Target = ActionListener;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for KeyboardActionScriptInputJPanelAnonymous6 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



pub struct KeyboardActionScriptInputJPanelAnonymous7 {
    pub base: ActionListener,
    pub jouter: *mut KeyboardActionScriptInputJPanel,
    pub jouter_rc: Option<Rc<RefCell<KeyboardActionScriptInputJPanel>>>,
}


impl KeyboardActionScriptInputJPanelAnonymous7 {

    pub fn new_struct(jouter: *mut KeyboardActionScriptInputJPanel, jouter_rc: Option<Rc<RefCell<KeyboardActionScriptInputJPanel>>>) -> Self {
        let mut this = Self {
            base: ActionListener::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut KeyboardActionScriptInputJPanel, jouter_rc: Option<Rc<RefCell<KeyboardActionScriptInputJPanel>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone()))))
    }
        

        pub fn actionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
            (unsafe { &mut *self.jouter }).releaseJRadioButtonActionPerformed(evt.clone());
        }
}
impl std::ops::Deref for KeyboardActionScriptInputJPanelAnonymous7 {
    type Target = ActionListener;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for KeyboardActionScriptInputJPanelAnonymous7 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



pub struct KeyboardActionScriptInputJPanelAnonymous8 {
    pub base: ActionListener,
    pub jouter: *mut KeyboardActionScriptInputJPanel,
    pub jouter_rc: Option<Rc<RefCell<KeyboardActionScriptInputJPanel>>>,
}


impl KeyboardActionScriptInputJPanelAnonymous8 {

    pub fn new_struct(jouter: *mut KeyboardActionScriptInputJPanel, jouter_rc: Option<Rc<RefCell<KeyboardActionScriptInputJPanel>>>) -> Self {
        let mut this = Self {
            base: ActionListener::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut KeyboardActionScriptInputJPanel, jouter_rc: Option<Rc<RefCell<KeyboardActionScriptInputJPanel>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone()))))
    }
        

        pub fn actionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
            (unsafe { &mut *self.jouter }).pressJRadioButtonActionPerformed(evt.clone());
        }
}
impl std::ops::Deref for KeyboardActionScriptInputJPanelAnonymous8 {
    type Target = ActionListener;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for KeyboardActionScriptInputJPanelAnonymous8 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



pub struct KeyboardActionScriptInputJPanelAnonymous9 {
    pub base: ActionListener,
    pub jouter: *mut KeyboardActionScriptInputJPanel,
    pub jouter_rc: Option<Rc<RefCell<KeyboardActionScriptInputJPanel>>>,
}


impl KeyboardActionScriptInputJPanelAnonymous9 {

    pub fn new_struct(jouter: *mut KeyboardActionScriptInputJPanel, jouter_rc: Option<Rc<RefCell<KeyboardActionScriptInputJPanel>>>) -> Self {
        let mut this = Self {
            base: ActionListener::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut KeyboardActionScriptInputJPanel, jouter_rc: Option<Rc<RefCell<KeyboardActionScriptInputJPanel>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone()))))
    }
        

        pub fn actionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
            (unsafe { &mut *self.jouter }).keyNameJComboBoxActionPerformed(evt.clone());
        }
}
impl std::ops::Deref for KeyboardActionScriptInputJPanelAnonymous9 {
    type Target = ActionListener;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for KeyboardActionScriptInputJPanelAnonymous9 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



