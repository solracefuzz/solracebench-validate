import subprocess
import time
import socket
import json
import os
import base64
import threading

from collections import defaultdict
from solana.rpc.api import Client
from solders.message import Message
from solders.keypair import Keypair
from solders.instruction import Instruction, AccountMeta
from solders.hash import Hash
from solders.transaction import Transaction
from solders.pubkey import Pubkey
from solders.keypair import Keypair
from solders.rpc.requests import GetAccountInfo
from solders.rpc.config import RpcAccountInfoConfig
from solders.pubkey import Pubkey
from solders.account_decoder import UiAccountEncoding,UiDataSliceConfig
from solders.system_program import create_account, CreateAccountParams


url = "http://localhost:8899"
name = "tod26"
program_file = f"tod/{name}.so"

def wait_for_port(port, host='localhost', timeout=30):
    """等待指定端口可用"""
    start_time = time.time()
    while True:
        try:
            with socket.create_connection((host, port), timeout=1):
                print(f"Port {port} is ready!")
                return True
        except (ConnectionRefusedError, socket.timeout):
            if time.time() - start_time >= timeout:
                raise TimeoutError(f"Timeout waiting for port {port}")
            time.sleep(1)


def send_single_ins_tx(payer, instruction, signers):
    ixns = [instruction]
    msg = Message(ixns, payer.pubkey())
    client = Client(url)
    blockhash = client.get_latest_blockhash().value.blockhash
    return client.send_transaction(Transaction(signers, msg, blockhash))

def send_single_ins_tx_helper(payer, program_id, instruction_data, signers, accounts):
    instruction = Instruction(program_id, instruction_data, accounts)
    print(instruction)
    return send_single_ins_tx(payer, instruction, signers)

def deploy_program(payer, program_keypair_path, program_filename):
    subprocess.run(
            ["solana", "program-v4", "deploy", "--program-keypair", program_keypair_path, program_filename, "--commitment", "confirmed"],
            check=True, # 检查返回码，非零时抛出异常
            capture_output=False,
            text=True
        )

def create_state_account(payer, program_id, state_account):
    instruction = create_account(
        CreateAccountParams(
            from_pubkey=payer.pubkey(), to_pubkey=state_account.pubkey(),
            lamports=1000000000, space=0, owner=program_id)
    )
    return send_single_ins_tx(payer, instruction, [payer, state_account])

class TransactionWorker(threading.Thread):
    def __init__(self, tx_sender, program_id, state_account_pubkey, instruction_data):
        super().__init__()
        self.tx_sender = tx_sender
        self.program_id = program_id
        self.state_account_pubkey = state_account_pubkey
        self.instruction_data = instruction_data

    def run(self):
        signers = [self.tx_sender]
        tx_sig = send_single_ins_tx_helper(self.tx_sender, self.program_id, self.instruction_data, signers, [
            AccountMeta(self.state_account_pubkey, False, True) # pubkey, is_signer, is_writable 
        ],).value
        print("tx:", tx_sig)
        client = Client(url)
        client.confirm_transaction(tx_sig, "finalized", 0.01)   

def parse_bracketed_array(line):
    line = line.strip()
    if not (line.startswith('[') and line.endswith(']')):
        raise ValueError(f"格式错误：'{line}' 应包裹在方括号内")

    content = line[1:-1].strip()
    if not content:  # 空数组 []
        return []
    
    elements = content.split(',')
    try:
        return [int(elem.strip()) for elem in elements]
    except ValueError:
        raise ValueError(f"无法解析为整数数组: '{content}'")

def parse_input_file(file_path):
    try:
        with open(file_path, 'r') as file:
            lines = [line.strip() for line in file.readlines()]
            
            if len(lines) < 4:
                raise ValueError("文件格式错误：至少需要4行数据")
                
            name = lines[0]
            programid = lines[1]
            stateid = lines[2]

            instruction_data1 = bytes(parse_bracketed_array(lines[3]))
            instruction_data2 = bytes(parse_bracketed_array(lines[4]))
            
            return name, programid, stateid, instruction_data1, instruction_data2
            
    except FileNotFoundError:
        raise FileNotFoundError(f"文件不存在: {file_path}")
    except Exception as e:
        raise RuntimeError(f"解析失败: {str(e)}")

def main():
    with open(os.path.expanduser("~") + '/.config/solana/id.json', 'r') as f:
        secret_key = json.load(f)
    tx_sender = Keypair.from_bytes(bytes(secret_key))
    print("tx sender:", tx_sender.pubkey())

    with open('todUCvokHyZ6K9oHE7QWW6AkTGSZrEZQPxP9fKYMtwm.json', 'r') as f:
        secret_key = json.load(f)
    program_keypair = Keypair.from_bytes(bytes(secret_key))
    print("program:", program_keypair.pubkey())

    program_id = Pubkey.from_string("todUCvokHyZ6K9oHE7QWW6AkTGSZrEZQPxP9fKYMtwm")

    with open('./tse7zb9kZeqAfRm7Lh5y7wM1h7iah3XvQMgT2D8J472.json', 'r') as f:
        secret_key = json.load(f)
    state_account = Keypair.from_bytes(bytes(secret_key))
    print("state_account:", state_account.pubkey())

    # with open('./tmp.json', 'r') as f:
    #     secret_key = json.load(f)
    # tmp_account = Keypair.from_bytes(bytes(secret_key))

    _, _, stateid, instruction_data1, instruction_data2 = parse_input_file(f"tod_in/{name}.txt");
    print("instruction_data1:", list(instruction_data1))
    print("instruction_data2:", list(instruction_data2))

    # main
    print(f"\n--- Order1 ---")
    try:
        print("starting validator")
        validator = subprocess.Popen(
            [
                "solana-test-validator", "--reset",
                # "--account", stateid, f"tod_in/{name}_state.json"
            ], 
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        )
        wait_for_port(8899)
        time.sleep(2)

        print("init...")
        deploy_program(tx_sender, f"{program_id}.json", program_file)
        client = Client(url)
        tx_sig = create_state_account(tx_sender, program_id, state_account).value
        client.confirm_transaction(tx_sig, "finalized", 0.01)    
        tx_sig = send_single_ins_tx_helper(tx_sender, program_id, instruction_data1, [tx_sender, program_keypair], [
            AccountMeta(state_account.pubkey(), False, True), # pubkey, is_signer, is_writable
            AccountMeta(program_id, True, False)
        ],).value
        client.confirm_transaction(tx_sig, "confirmed", 0.01)

        print("submit transcation...")
        # tx1
        signers = [tx_sender, program_keypair]
        tx_sig = send_single_ins_tx_helper(tx_sender, program_id, instruction_data1, signers, [
            AccountMeta(state_account.pubkey(), False, True), # pubkey, is_signer, is_writable
            AccountMeta(program_id, True, False)
        ],).value
        print("tx1:", tx_sig)
        client = Client(url)
        client.confirm_transaction(tx_sig, "confirmed", 0.01)
        # print(client.get_signature_statuses([tx_sig], True))

        # tx2
        # signers = [tx_sender, program_keypair]
        signers = [tx_sender]
        tx2_sig = send_single_ins_tx_helper(tx_sender, program_id, instruction_data2, signers, [
            AccountMeta(state_account.pubkey(), False, True), # pubkey, is_signer, is_writable 
            # AccountMeta(program_id, True, False)
            AccountMeta(tx_sender.pubkey(), True, False)
        ],).value
        print("tx2:", tx2_sig)
        client = Client(url)
        client.confirm_transaction(tx2_sig, "confirmed", 0.01)
        # print(client.get_signature_statuses([tx2_sig], True))
    
        state_content = client.get_account_info(state_account.pubkey(), "confirmed").value.to_json()
        print(state_content)

        # os.makedirs(f"./tod_out/{name}/", exist_ok=True)
        f = open(f"./tod_out/{name}_oreder1.json", "w")
        f.write(state_content)
        f.close()
    finally:
        validator.terminate()
        validator.wait()
        print("\nValidator stopped")

    print(f"\n--- Order2 ---")
    try:
        print("starting validator")
        validator = subprocess.Popen(
            [
                "solana-test-validator", "--reset",
                # "--account", stateid, f"tod_in/{name}_state.json"
            ], 
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        )
        wait_for_port(8899)
        time.sleep(2)

        print("init...")
        deploy_program(tx_sender, f"{program_id}.json", program_file)
        client = Client(url)
        tx_sig = create_state_account(tx_sender, program_id, state_account).value
        client.confirm_transaction(tx_sig, "finalized", 0.01)    
        tx_sig = send_single_ins_tx_helper(tx_sender, program_id, instruction_data1, [tx_sender, program_keypair], [
            AccountMeta(state_account.pubkey(), False, True), # pubkey, is_signer, is_writable
            AccountMeta(program_id, True, False)
        ],).value
        client.confirm_transaction(tx_sig, "confirmed", 0.01)

        print("submit transcation...")
        # tx2
        # signers = [tx_sender, program_keypair]
        signers = [tx_sender]
        tx2_sig = send_single_ins_tx_helper(tx_sender, program_id, instruction_data2, signers, [
            AccountMeta(state_account.pubkey(), False, True), # pubkey, is_signer, is_writable 
            # AccountMeta(program_id, True, False)
            AccountMeta(tx_sender.pubkey(), True, False)
        ],).value
        print("tx2:", tx2_sig)
        client = Client(url)
        print(client.confirm_transaction(tx2_sig, "confirmed", 0.01))  
        # print(client.get_signature_statuses([tx2_sig], True))

        # tx1
        signers = [tx_sender, program_keypair]
        tx_sig = send_single_ins_tx_helper(tx_sender, program_id, instruction_data1, signers, [
            AccountMeta(state_account.pubkey(), False, True), # pubkey, is_signer, is_writable 
            AccountMeta(program_id, True, False)
        ],).value
        print("tx1:", tx_sig)
        client = Client(url)
        print(client.confirm_transaction(tx_sig, "confirmed", 0.01))
        # print(client.get_signature_statuses([tx_sig], True))

        state_content2 = client.get_account_info(state_account.pubkey(), "confirmed").value.to_json()
        print(state_content2)

        # os.makedirs(f"./tod_out/{name}/", exist_ok=True)
        f = open(f"./tod_out/{name}_oreder2.json", "w")
        f.write(state_content2)
        f.close()
    finally:
        validator.terminate()
        validator.wait()
        print("\nValidator stopped")
    
    print(state_content)
    print(state_content2)
    if state_content != state_content2 :
        print("not equal")
    else:
        print("equal!!!")

if __name__ == "__main__":
    main()
